# Content inventory

The list of every fighter, move, rule, mode, screen, setting and file the game had at the freeze. Cut-over is held to it: before the translation is deleted, every line here is ticked, or dropped by the maintainer's word (spec #442, DF7 #449).

## How to read it

- **Taken from the freeze, `178b531`.** Every line was written from the code and data at that commit, not from memory, plans or issues. Each line names what in that code shows it exists: a path from the repository root and a line number at `178b531`, and the symbol, key or label in backticks. Binary files are named by path alone. Later commits (DF3 to DF6, and `sf-game --lifted` among them) are not part of it.
- **One thing per line, each with a box to tick.** A line is ticked once the lifted game has that thing, checked at cut-over. Some lines group many things of one kind, and say so in their wording.
- **"(developer)"** marks something only a developer switch or tool reaches. **"(?)"** marks a line whose writer was not sure it counts or was not sure of its reading. Both are on the list of rulings below.
- **What-if** marks an era style a fighter never had in that series; the game offers those only with the what-if styles setting on.

## How it was made, and what it does not prove

- Seven read-only sweeps of the frozen checkout, one per section, and a second sweep over the modes and screens code the first one could not finish. Nothing was built or run for it: every line comes from reading the code. What a fight actually does is for the data export (DF8, #450) and side-by-side play at cut-over.
- Every `path:line` citation was checked by script against `178b531`. The file exists, the line is in range, and the named symbol or the item's own label is within six lines of it. The citations that check flags are rows of a table whose name is further up, and were read by hand.
- **Coverage gaps the sweeps reported:**
  - `crates/sf-engine/src/tasks.rs` (8,394 lines) was read by its function index, flow and screen-state lists, and excerpts, not line by line. Its attract, ending, bonus-stage, continue and service-test bodies may hold screens with no line here. Most of those are the 1987 program's own, which the lifted engine runs and the copied proof checks.
  - `netplay/` internals and `replay/native.rs` were searched rather than read.
  - Parts of `front/session.rs`, `front/settings.rs`, `front/select.rs`, `overlay.rs`, the `front/fight/` effect modules, `crates/sf-host/src/` and the VS screen builders were searched and sampled.
  - The CPU's 1987 attack routines are one line per fighter. Universal mechanics such as blocking appear only where a rule or the move list names them.
  - The 1987 normals have no move names in the code; the names here are plain descriptions from the builder comments and pose names.

## Sign-off

- [x] **Read and signed off by the maintainer.** Date: 2026-12-26. Lines struck: 10. Lines added: none.

### Rulings

**Ruled 2026-12-25: the maintainer took every recommendation below.** Under each ruling, **Applied** says what it did to the lines. Those lines are marked in place and have no box:

- a struck line reads `~~like this~~ *(struck, ruling N: …)*`;
- a line kept as a record but not held at cut-over starts `*(information, not held: ruling N, …)*`.

**What the rulings left:** of the 1,894 lines written, 10 are struck, 163 are kept as information, and 1,721 are held.

1. **Built but not reachable by a player at the freeze.** `RELEASED_WAVES = 0` (`crates/sf-video/src/background_bank.rs:176`), so no bonus challenger is on a select screen. Evil Ryu is reached only by the Arcade awakening and developer flags. M. Bison has no player route. Also built but uncalled:
   - the older `bonus.rs` and `bonus_arcade.rs` modules;
   - the intros, taunts and one-line win quotes in `arcade.rs`;
   - 16 stage names in `theme.rs` with no stage records;
   - era costume and palette-number choices that nothing draws;
   - the greyed BONUS CHALLENGERS and SECRET RIVALS rows;
   - SF KESSEN's Versatile stocks, which no move spends;
   - the legacy `[tour]` keys.

   *Recommendation:* hold what a player can reach today: the Evil Ryu awakening, the greyed rows as greyed, and the `[tour]` keys as file keys a player's file may carry. List Evil Ryu's and M. Bison's built kits and the 26 unreleased challengers as information, not held. Strike the uncalled code: `bonus.rs`, `bonus_arcade.rs`, the uncalled `arcade.rs` text, the 16 stage names, the undrawn costume and palette choices, and the unspent Versatile stocks.

   **Applied:** 10 lines struck. They are the five fighters' costume lines, the costume and palette-number choices, the Versatile stocks row, and the two older-module lines. The uncalled `arcade.rs` text and the 16 stage names had no lines.

   39 lines are kept as information:
   - Evil Ryu as a roster challenger (5);
   - M. Bison's kit (8);
   - the 26 unreleased challengers.

   **Held:** the awakening reaches every Evil Ryu form except Kage (`for_awakening`, `crates/sf-engine/src/config.rs:512`), so those form lines are held. One of them, the SF6 profile, was wrongly marked "(developer)", and is corrected.
2. **Developer-only things.** Developer flags a player can type (`--evil-ryu-*`, `--kage-*`, `--stronger-cpu` and its CPU STYLE rows), the developer binaries (`sf-dev`, `sf-engine`, `sf-compare`, `sf-audio`, `sf-art`) and their flags, the headless `ladder.rs`, and the test-only environment variables `SF_LOOK_IDS`, `SF_LOOKS` and `SF_ROUNDS`. *Recommendation:* listed for information, not held at cut-over. `sf-relay` ships, so it is held.

   **Applied:** 124 lines are kept as information. They are every line marked "(developer)", the Kage lines, and the lines in the two developer sections.
3. **Where the code and its own words disagree.** The code wins for the inventory in every case:
   - the throws doc comment at `crates/sf-engine/src/combo/throw.rs:8` says throws are on in Pure Footsies, but the preset table turns them off;
   - `.recomp.json` calls the art pack optional for Dramatic Battle, while the packages include it;
   - `recomplauncher.json` offers window scale 2–5 where the file takes 1–20, and its saves list leaves out `sf-game.log`, the `.rejected` copies and drop-in looks.

   *Recommendation:* the wording fixes are document-only and can go in without moving the freeze; I'd do them as a separate small change.

   **Applied:** the lines follow the code. The wording fixes were made on 2026-12-26, as a separate document-only change:
   - the throws comment now names Definitive Overhaul and Custom as the presets with throws on;
   - `.recomp.json` says the art pack is included in the release packages;
   - `recomplauncher.json`'s scale help says the file takes 1 to 20;
   - its saves list adds the three `.rejected` copies and widens `shaders/saved` to `shaders`, so drop-in looks are kept.

   `sf-game.log` stays out of the saves list, because it is overwritten at every launch and `{data}` is already listed as the logs folder.
4. **The player's files at cut-over.** The spec already says their files, bindings and settings keep working. So cut-over reads `settings.toml`, `match_config.toml`, `bindings.toml` and `world_tour.toml`, including the legacy migrations listed. Replays are tied to version and commit, so old replays are refused by any new build. *Recommendation:* hold the four files and their migrations, and accept that replays from before cut-over are refused, as any release already does.

   **Applied:** no lines changed; the file and migration lines are held as written.
5. **Things a player might expect that the game does not have.**
   - no colour select screen;
   - no dummy recording or playback, and no separate damage readout, in Training;
   - no target combos or chains outside the Modern auto combo;
   - no title theme in the music pack;
   - no committed Japanese announcer pack;
   - no saved 1987 high scores.

   *Recommendation:* none of these is content to hold. They are noted so nobody adds them by mistake.

   **Applied:** no lines.
6. **How fine the lines are.** Normals, Balanced Roster's tuning changes, Kage's 71 redrawn poses, and the FM effects and samples are each grouped. *Recommendation:* keep them grouped. The data export (DF8) carries the frame-level detail, and cut-over compares against it.

   **Applied:** no lines changed.
7. **Moves the move list doesn't show.** Throws are not rows in the pause MOVES panel (except Evil Ryu's), and Ryu's and Ken's ST command normals and throws work in fights but aren't in the move-list registry. Evil Ryu and Kage appear under both Ryu and the bonus challengers. *Recommendation:* hold them as moves, since the fight does them. Keep the duplicate Evil Ryu lines, which tick together.

   **Applied:** no lines changed; the throw and command-normal lines are held.
8. **Two faults found on the way.** These aren't inventory lines:
   - a `world_tour.toml` that fails to parse gets no `.rejected` copy and is overwritten by the next World Tour change;
   - refused replays still count towards the 20 kept on disk.

   *Recommendation:* file them as issues labelled `waits-on-move`, to be fixed in the lifted game.

   **Applied:** filed as #453 and #454.

## Fighters

### Fighters, part 1 (Ryu, Ken, Retsu, Geki, Joe) and all gauges

Conventions: the six plain normals are written `LP MP HP LK MK HK` (standing, crouching, jumping). Era styles need the era engine (`MatchConfig::era_select_enabled`, `crates/sf-engine/src/config.rs:777`: Definitive Overhaul, or Custom with balanced roster). "what-if" styles show only with the what-if style option on. "throw (generic)" is the Forward/Back + HP/HK close throw with a 7-frame tech, on by the `throws` toggle (Definitive Overhaul and Custom presets), never in the 1987 style.

#### Rules common to these fighters

- [x] Close-range throw: Forward/Back + HP or HK within 48 px; the generic throw of every non-1987 style when `throws` is on — `crates/sf-engine/src/fighter.rs:10477` (`try_throw`), `crates/sf-engine/src/combo/throw.rs:56` (`RANGE`), `crates/sf-engine/src/config.rs:401` (`throws: true`) *(lifted: both fighters need a throw in their data; Ryu, Ken and the ten built as a player's have one, the CPU's ten as the ROM has them none yet, ADR-0060)*
- [x] Throw tech: 7-frame window on a generic throw — `crates/sf-engine/src/combo/throw.rs:84` (`TECH_WINDOW`)

#### Ryu

- [ ] Fighter: Ryu (1987 ROM move table `0x1605c`, driven by the human input handler) — `crates/sf-engine/src/roster.rs:123` (`TournamentFighter::move_table`)
- ~~Ryu costumes: 1987, SF2, Alpha, SF5, SF6 (by style family; 8 palettes) — `crates/sf-engine/src/era.rs:657` (`costumes`)~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- [ ] Ryu × 1987 (`SF1`), normals: LP MP HP LK MK HK, stand/crouch/jump (no throws) — `crates/sf-engine/src/moves.rs:1707` (`NORMALS_LINE`)
- [ ] Ryu × 1987 specials: HADOKEN, SHORYUKEN, TATSUMAKI — `crates/sf-engine/src/moves.rs:1124` (`REGISTRY`)
- [ ] Ryu × SF1+: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic, crosses to the other side) — `crates/sf-engine/src/moves.rs:1124` (`REGISTRY`), `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Ryu × SF2 WW: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic); no gauge — `crates/sf-engine/src/moves.rs:1124` (`REGISTRY`), `crates/sf-engine/src/era_fight.rs:341` (`RevisionDelta::of`)
- [ ] Ryu × SF2 CE: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic); no gauge — `crates/sf-engine/src/moves.rs:1124` (`REGISTRY`), `crates/sf-engine/src/era_fight.rs:342` (`RevisionDelta::of`)
- [ ] Ryu × SF2 HF: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI; throw (generic) — `crates/sf-engine/src/era_fight/sf3.rs:277` (`sf2_air_tatsumaki_available`)
- [ ] Ryu × SF2 Super: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, SHAKUNETSU HADOKEN; throw (generic) — `crates/sf-engine/src/moves.rs:1652` (`tournament_move_list`), `crates/sf-engine/src/era_fight/sf3.rs:277`
- [ ] Ryu × SF2 ST (Standard) specials: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, SHAKUNETSU HADOKEN — `crates/sf-engine/src/moves.rs:1652` (`tournament_move_list`)
- [ ] Ryu × SF2 ST (Standard) super: SHINKU HADOKEN — `crates/sf-engine/src/moves.rs:1680` (`tournament_move_list`)
- [ ] Ryu × SF2 ST (Standard) command normals: Collarbone Breaker (forward+MP), Solar Plexus Smasher (forward+HP); not in the SF2 move-list entries (?) — `crates/sf-engine/src/fighter/st_ryu_normals.rs:539` (`st_ryu_forward_punch`)
- [ ] Ryu × SF2 ST (both loadouts) Super Turbo normals: distinct close/far standing normals (close LP/MP/HP/LK/MK/HK) and crouching normals — `crates/sf-engine/src/fighter/st_ryu_normals.rs:477` (`st_ryu_standing_header`)
- [ ] Ryu × SF2 ST (both loadouts) Super Turbo jump attacks — `crates/sf-engine/src/data_bank/st_ryu_air.rs:88` (`pointer_offset`)
- [ ] Ryu × SF2 ST throws (vs Ryu or Ken in ST): shoulder throw (punch), flip throw (kick); generic throw against others — `crates/sf-engine/src/fighter/st_ryu_throw.rs:400` (`st_throw_input_family`), `crates/sf-engine/src/fighter/st_ryu_throw.rs:380` (`st_throw_shotos`)
- [ ] Ryu × SF2 ST (Old, "O.Ryu"): HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, SHAKUNETSU HADOKEN; no super, no command normals — `crates/sf-engine/src/moves.rs:1652`, `crates/sf-engine/src/era.rs:634` (`loadouts`)
- [ ] Ryu × SFZ1: HADOKEN, SHORYUKEN, TATSUMAKI; supers SHINKUU HADOKEN, SHINKUU TATSUMAKI; ALPHA COUNTER (P), ALPHA COUNTER (K); throw (generic) — `crates/sf-engine/src/era_fight.rs:111` (`RYU_ALPHA_SUPERS`), `crates/sf-engine/src/moves.rs:1608`
- [ ] Ryu × SFZ2: SFZ1's moves plus COLLARBONE BREAKER (forward+MP overhead) — `crates/sf-engine/src/era_fight.rs:108` (`COLLARBONE_BREAKER`)
- [ ] Ryu × SFZ2A: same list as SFZ2 — `crates/sf-engine/src/era_fight.rs:111` (`RYU_ALPHA_SUPERS`)
- [ ] Ryu × SFZ3 A-ISM: HADOKEN, SHORYUKEN, TATSUMAKI, COLLARBONE BREAKER; supers SHINKUU HADOKEN, METSU SHORYUKEN (Lv3), SHINKUU TATSUMAKI; ALPHA COUNTER (P/K) — `crates/sf-engine/src/era_fight.rs:111`
- [ ] Ryu × SFZ3 V-ISM: HADOKEN, SHORYUKEN, TATSUMAKI, COLLARBONE BREAKER, CUSTOM COMBO, ALPHA COUNTER (P/K); no supers — `crates/sf-engine/src/moves.rs:1586` (`CUSTOM COMBO`), `crates/sf-engine/src/era_fight/alpha_moves.rs:156` (`AlphaMove::available`)
- [ ] Ryu × SFZ3 X-ISM: HADOKEN, SHORYUKEN, TATSUMAKI, COLLARBONE BREAKER; super SHINKUU HADOKEN only; no Alpha Counter — `crates/sf-engine/src/era_fight/alpha_moves.rs:156`, `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Ryu × SF3 NG: HADOKEN, SHORYUKEN, TATSUMAKI, JOUDAN SOKUTOGERI, PARRY, UNIVERSAL OVERHEAD; Super Art I SHINKUU HADOKEN / II SHIN SHORYUKEN / III DENJIN HADOKEN (one per loadout) — `crates/sf-engine/src/era_fight/sf3.rs:385` (`sf3_active_moves`), `crates/sf-engine/src/era_fight/sf3.rs:44` (`RYU_ARTS`)
- [ ] Ryu × SF3 2I: NG's moves plus AIR TATSUMAKI, EX HADOKEN, EX SHORYUKEN, EX TATSUMAKI, EX AIR TATSUMAKI, EX JOUDAN SOKUTOGERI — `crates/sf-engine/src/era_fight/sf3.rs:142` (`EX_COMMANDS`), `crates/sf-engine/src/era_fight/sf3.rs:349` (`sf3_ex_enabled`)
- [ ] Ryu × SF3 3S: same list as 2I, plus red parry (parry during blockstun) — `crates/sf-engine/src/era_fight/sf3.rs:556` (`sf3_track_input`)
- [ ] Ryu × SF4: HADOKEN, SHORYUKEN, TATSUMAKI SENPUKYAKU, each with EX; super SHINKU HADOKEN; Ultra METSU HADOKEN (Ultra I only); FOCUS ATTACK; dash/backdash and focus-cancel dash — `crates/sf-engine/src/era_fight/sf4.rs:277` (`RYU`), `crates/sf-engine/src/era_fight/sf4.rs:392`, `crates/sf-engine/src/era_fight/sf4.rs:682` (`era_sf4_dash`)
- [ ] Ryu × SSF4: SF4's moves plus Ultra II METSU SHORYUKEN (chosen instead of Ultra I) — `crates/sf-engine/src/era_fight/sf4.rs:277`, `crates/sf-engine/src/era.rs:634`
- [ ] Ryu × AE2012: same move list as SSF4 — `crates/sf-engine/src/era_fight/sf4.rs:277`
- [ ] Ryu × USF4: SSF4's moves plus RED FOCUS ATTACK, delayed wake-up, and Ultra Double (both Ultras) loadout — `crates/sf-engine/src/era_fight/sf4.rs:392`, `crates/sf-engine/src/era.rs:634`
- [ ] Ryu × SF5 (V-Skill I / V-Trigger I): HADOKEN, SHORYUKEN, TATSUMAKI, EX SHORYUKEN, EX HADOKEN, EX TATSUMAKI SENPUKYAKU; Critical Art SHINKU HADOKEN; V-Skill MIND'S EYE; V-Trigger DENJIN RENKI; V-Reversal HASHOGEKI; throw (generic) — `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`), `crates/sf-engine/src/era_fight/sf5.rs:446` (`trigger`)
- [ ] Ryu × SF5 AE: SF5's moves plus V-Trigger II KAKKO FUBATSU with follow-up ISSHIN — `crates/sf-engine/src/era_fight/sf5.rs:468` (`trigger_follow_up`)
- [ ] Ryu × SF5 CE: AE's moves plus V-Skill II THRUST STRIKE, V-SHIFT, V-Shift Break FUMIKOMI JODAN KAIRIGERI — `crates/sf-engine/src/era_fight/sf5.rs:421` (`skill`), `crates/sf-engine/src/era_fight/sf5.rs:510` (`shift_break`)
- [ ] Ryu × SF6 specials: HADOKEN, SHORYUKEN, TATSUMAKI, HASHOGEKI, DENJIN CHARGE — `crates/sf-engine/src/era_fight/sf6.rs:369` (`sf6_active_moves`), `crates/sf-engine/src/era_fight/sf6.rs:405`
- [ ] Ryu × SF6 Super Arts: SHINKU HADOKEN, SHIN HASHOGEKI, SHIN SHORYUKEN (level 3 at low life is the Critical Art) — `crates/sf-engine/src/era_fight/sf6.rs:149` (`arts`)
- [ ] Ryu × SF6 OD: OD HADOKEN, OD SHORYUKEN, OD TATSUMAKI, OD HASHOGEKI — `crates/sf-engine/src/era_fight/sf6.rs:432`
- [ ] Ryu × SF6 system: DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; throw (generic) — `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Ryu × SF KESSEN (Balanced / Versatile / Super loadouts): plays the SF2 ST Standard moveset (specials, SHAKUNETSU HADOKEN, AIR TATSUMAKI, SHINKU HADOKEN, command normals, ST normals and throws) with KESSEN meters and stun; Ryu is the only fighter with a kit; no Versatile move exists — `crates/sf-engine/src/era.rs:339` (`StylePick::moveset`), `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

#### Ryu transformations (?) (see open questions; the bonus challenger Evil Ryu is another section)

- [ ] (?) Satsui awakening: Ryu turns into Evil Ryu in the Arcade Thailand decider, kit chosen by his style — `crates/sf-engine/src/tasks.rs:6453` (`SatsuiAwakening`), `crates/sf-engine/src/config.rs:512` (`for_awakening`)
- *(information, not held: ruling 2, developer only)* (developer) Flags `--evil-ryu-usf2`, `-alpha2`, `-alpha3-a/-v/-x`, `-ae2012`, `-ae2012-ultra2`, `-usf4`, `-sf6`, `--kage-sfv`, `--kage-sfv-ii` give P1 Ryu those kits — `crates/sf-game/src/main.rs:182`, `crates/sf-engine/src/config.rs:474` (`EvilRyuPlaytest`)
- [ ] (?) Evil Ryu, SF1+/SF2 form: HADOKEN, SHAKUNETSU HADOKEN, METSU SHORYUKEN, TATSUMAKI, ASHURA SENKU FORWARD/BACKWARD, RAGING DEMON — `crates/sf-engine/src/front/moves.rs:203` (`with_evil_ryu_moves`), `crates/sf-engine/src/front/moves.rs:301`
- [ ] (?) Evil Ryu, SFZ2 form: SHINKUU HADOKEN, MESSATSU GOSHORYU, SHINKUU TATSUMAKI, COLLARBONE BREAKER, SENPUKYAKU, AIR TATSUMAKI, ASHURA SENKU, HADO NO KAMAE (fake), TOMOE NAGE, Custom Combo, Alpha Counter, RAGING DEMON (Lv3) — `crates/sf-engine/src/era_fight.rs:118` (`EVIL_RYU_ALPHA_MOVES`), `crates/sf-engine/src/front/moves.rs:342`
- [ ] (?) Evil Ryu, SFZ3 form (A/V/X): as SFZ2 form plus SHAKUNETSU HADOKEN; SHOULDER THROW, AIR SHOULDER THROW, TOMOE NAGE; A/V counters renamed, V gets VARIABLE COMBO, V/X lose supers — `crates/sf-engine/src/era_fight.rs:118`, `crates/sf-engine/src/front/moves.rs:353`
- [ ] (?) Evil Ryu, AE2012 / USF4 form: METSU HADOKEN, MESSATSU GOSHORYU, HADOKEN, SHORYUKEN, TATSUMAKI SENPUKYAKU, SHAKUNETSU HADOKEN, AIR TATSUMAKI, RYUSOKYAKU (with EX), ZUGAIHASATSU, ASHURA SENKU, RAGING DEMON, SHOULDER THROW, TOMOE NAGE — `crates/sf-engine/src/era_fight/sf4.rs:285` (`EVIL_RYU_SF4`), `crates/sf-engine/src/front/moves.rs:330`
- [ ] (?) Evil Ryu, SF6 form: HADOKEN, SHORYUKEN, TATSUMAKI, SHAKUNETSU HADOKEN, ASHURA SENKU F/B, RYUSOKYAKU, supers SHINKU HADOKEN, SHIN HASHOGEKI, METSU SHORYUKEN, OD versions, Drive moves, SHUN GOKU SATSU (CA) — `crates/sf-engine/src/era_fight/sf6.rs:369`, `crates/sf-engine/src/front/moves.rs:203`
- *(information, not held: ruling 2, developer only)* (developer) Kage (SF5 CE): SHORYUKEN, HADOKEN, SHAKUNETSU HADOKEN, KUREKIJIN, RYUSOKYAKU, EX versions, ZUGAIHASATSU, TENMAKUJINKYAKU, METSU SHORYUKEN (CA), SENHA KASSATSU / SEKIEIKEN, TAIGYAKU MUDO / RIKUDO OSATSU, ASHURA SENKU F/B, MISOGI, SENBUGEKI, YASHAZUKI, V-SHIFT, SHUN GOKU SATSU (VT II) — `crates/sf-engine/src/era_fight/sf5.rs:350` (`KAGE_SPECIALS`), `crates/sf-engine/src/era_fight/sf5.rs:682`

#### Ken

- [ ] Fighter: Ken (1987 ROM move table `0x1662c`, human input handler) — `crates/sf-engine/src/roster.rs:124`
- ~~Ken costumes: 1987, SF2, Alpha, SF6 (no SF5 costume) — `crates/sf-engine/src/era.rs:657` (`costumes`)~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- [ ] Ken × 1987 normals: LP MP HP LK MK HK, stand/crouch/jump — `crates/sf-engine/src/moves.rs:1707`
- [ ] Ken × 1987 specials: HADOKEN, SHORYUKEN, TATSUMAKI — `crates/sf-engine/src/moves.rs:1124`
- [ ] Ken × SF1+: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic) — `crates/sf-engine/src/moves.rs:1124`
- [ ] Ken × SF2 WW: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic) — `crates/sf-engine/src/moves.rs:1124`, `crates/sf-engine/src/era_fight.rs:341`
- [ ] Ken × SF2 CE: HADOKEN, SHORYUKEN, TATSUMAKI; throw (generic) — `crates/sf-engine/src/moves.rs:1124`, `crates/sf-engine/src/era_fight.rs:342`
- [ ] Ken × SF2 HF: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI; throw (generic) — `crates/sf-engine/src/era_fight/sf3.rs:277`
- [ ] Ken × SF2 Super: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI; throw (generic) — `crates/sf-engine/src/era_fight/sf3.rs:277`
- [ ] Ken × SF2 ST (Standard) specials: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI — `crates/sf-engine/src/moves.rs:1124`, `crates/sf-engine/src/era_fight/sf3.rs:277`
- [ ] Ken × SF2 ST (Standard) kick specials: KAMA BARAI GERI, NATA OTOSHI GERI, OSOTO MAWASHI GERI (holding kick takes a branch) — `crates/sf-engine/src/moves.rs:1635`, `crates/sf-engine/src/era_fight.rs:1170` (`st_new_ken_kicks`)
- [ ] Ken × SF2 ST (Standard) super: SHORYUREPPA — `crates/sf-engine/src/moves.rs:1680`
- [ ] Ken × SF2 ST (both loadouts) Super Turbo jump and jump-attack moves — `crates/sf-engine/src/data_bank/st_ken_air_normals.rs:8`, `crates/sf-engine/src/data_bank/st_ken_jump.rs:7`
- [ ] Ken × SF2 ST throws (vs Ryu): shoulder throw (punch), Hell Wheel (kick), Knee Bash (MK, Standard only), air throw (Standard only); generic throw against others, including Ken — `crates/sf-engine/src/fighter/st_ryu_throw.rs:400`, `crates/sf-engine/src/fighter/st_ryu_throw.rs:312` (`try_st_ken_air_throw`), `crates/sf-engine/src/combo/throw.rs:158` (`StRyuThrowFamily`)
- [ ] Ken × SF2 ST (Old, "O.Ken"): HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI; no kick specials, no super — `crates/sf-engine/src/era.rs:634`, `crates/sf-engine/src/era_fight.rs:1170`
- [ ] Ken × SFZ1: HADOKEN, SHORYUKEN, TATSUMAKI; supers SHORYUREPPA, SHINRYUKEN; ALPHA COUNTER (P/K); throw (generic) — `crates/sf-engine/src/era_fight.rs:145` (`KEN_ALPHA_SUPERS`)
- [ ] Ken × SFZ2: SFZ1's moves plus INAZUMA KAKATO WARI (forward+MK overhead) — `crates/sf-engine/src/era_fight.rs:145`
- [ ] Ken × SFZ2A: same list as SFZ2 — `crates/sf-engine/src/era_fight.rs:145`
- [ ] Ken × SFZ3 A-ISM: SFZ2's moves plus super SHIPPU JINRAIKYAKU (Lv3) — `crates/sf-engine/src/era_fight.rs:145`
- [ ] Ken × SFZ3 V-ISM: HADOKEN, SHORYUKEN, TATSUMAKI, INAZUMA KAKATO WARI, CUSTOM COMBO, ALPHA COUNTER (P/K); no supers — `crates/sf-engine/src/moves.rs:1586`
- [ ] Ken × SFZ3 X-ISM: HADOKEN, SHORYUKEN, TATSUMAKI, INAZUMA KAKATO WARI, super SHORYUREPPA only — `crates/sf-engine/src/era_fight/alpha_moves.rs:156`
- [ ] Ken × SF3 NG: HADOKEN, SHORYUKEN, TATSUMAKI, PARRY, UNIVERSAL OVERHEAD; Super Art I SHORYUREPPA / II SHINRYUKEN / III SHIPPU JINRAIKYAKU — `crates/sf-engine/src/era_fight/sf3.rs:74` (`KEN_ARTS`), `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Ken × SF3 2I: NG's moves plus AIR TATSUMAKI, EX HADOKEN, EX SHORYUKEN, EX TATSUMAKI, EX AIR TATSUMAKI — `crates/sf-engine/src/era_fight/sf3.rs:142`
- [ ] Ken × SF3 3S: same as 2I plus red parry — `crates/sf-engine/src/era_fight/sf3.rs:556`
- [ ] Ken × SF4: HADOKEN, SHORYUKEN, TATSUMAKI SENPUKYAKU, each with EX; super SHORYUREPPA; Ultra SHINRYUKEN; FOCUS ATTACK; dash and focus cancel — `crates/sf-engine/src/era_fight/sf4.rs:298` (`KEN`)
- [ ] Ken × SSF4: SF4's moves plus Ultra II GUREN SENPUKYAKU — `crates/sf-engine/src/era_fight/sf4.rs:298`
- [ ] Ken × AE2012: same move list as SSF4 — `crates/sf-engine/src/era_fight/sf4.rs:298`
- [ ] Ken × USF4: SSF4's moves plus RED FOCUS ATTACK, delayed wake-up, Ultra Double — `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Ken × SF5: HADOKEN, SHORYUKEN, TATSUMAKI, EX SHORYUKEN, EX HADOKEN, EX TATSUMAKI SENPUKYAKU; Critical Art GUREN ENJINKYAKU; V-Skill QUICK STEP; V-Trigger HEAT RUSH; V-Reversal SENPU NATAOTOSHI — `crates/sf-engine/src/era_fight/sf5.rs:412` (`critical`), `crates/sf-engine/src/era_fight/sf5.rs:446`, `crates/sf-engine/src/era_fight/sf5.rs:500`
- [ ] Ken × SF5 AE: SF5's moves plus V-Trigger II SHINRYUKEN — `crates/sf-engine/src/era_fight/sf5.rs:446`
- [ ] Ken × SF5 CE: AE's moves plus V-Skill II RYUSENKYAKU, V-SHIFT, SHADOW THUNDER-KICK — `crates/sf-engine/src/era_fight/sf5.rs:421`, `crates/sf-engine/src/era_fight/sf5.rs:510`
- [ ] Ken × SF6 specials: HADOKEN, SHORYUKEN, TATSUMAKI, DRAGONLASH KICK, JINRAI KICK, QUICK DASH — `crates/sf-engine/src/era_fight/sf6.rs:169` (`extra`), `crates/sf-engine/src/era_fight/sf6.rs:412`
- [ ] Ken × SF6 Jinrai follow-ups (unnamed in the move list): low (down), overhead (forward), mid (no direction), each with kick — `crates/sf-engine/src/era_fight/sf6.rs:600`
- [ ] Ken × SF6 Super Arts: DRAGONLASH FLAME, SHIPPU JINRAIKYAKU, SHINRYU REPPA — `crates/sf-engine/src/era_fight/sf6.rs:149`
- [ ] Ken × SF6 OD: OD HADOKEN, OD SHORYUKEN, OD TATSUMAKI, OD DRAGONLASH KICK — `crates/sf-engine/src/era_fight/sf6.rs:432`
- [ ] Ken × SF6 system: DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; throw (generic) — `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Ken × SF KESSEN: not available — `crates/sf-engine/src/era.rs:429`

#### Retsu

- [ ] Fighter: Retsu (1987 ROM move table `0x16e6c`; picked by players only under non-Faithful presets) — `crates/sf-engine/src/roster.rs:126`
- [ ] Retsu × 1987: normals LP MP HP LK MK HK; special KIAI SHOT — `crates/sf-engine/src/moves.rs:1162` (`REGISTRY`)
- [ ] Retsu × SF1+: KIAI SHOT; throw (generic, lands in front; back reverses) — `crates/sf-engine/src/moves.rs:1162`, `crates/sf-engine/src/combo/throw.rs:72`
- [ ] Retsu × SF2 HF (what-if): KIAI SHOT, SHORYUKEN, IZUNA SHOULDER THROW, TOBI GERI, SENPUU KYAKU, HUNDRED MONK SLAPS; no super; throw (generic) — `crates/sf-engine/src/era_fight/what_if.rs:143` (`RETSU`)
- [ ] Retsu × SF2 ST (what-if): HF's list; Standard loadout adds super SHIN KIAIHOU (Old has none) — `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Retsu × SFZ3 (what-if): the six specials; A-ISM supers SHIN KIAIHOU, KIAI BAKUSAI, TENSEI RENGE; X-ISM SHIN KIAIHOU only; V-ISM none but CUSTOM COMBO; ALPHA COUNTER (A/V) — `crates/sf-engine/src/era_fight/what_if.rs:275`, `crates/sf-engine/src/moves.rs:1586`
- [ ] Retsu × SF3 3S (what-if): the six specials, EX KIAI SHOT, EX SHORYUKEN, EX TOBI GERI, EX SENPUU KYAKU; one Super Art per loadout (SHIN KIAIHOU / KIAI BAKUSAI / TENSEI RENGE); PARRY, UNIVERSAL OVERHEAD — `crates/sf-engine/src/era_fight/what_if.rs:330` (`what_if_moves`), `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Retsu × USF4 (what-if): the six specials with EX versions; super SHIN KIAIHOU; Ultra I KIAI BAKUSAI, Ultra II TENSEI RENGE (or both); FOCUS ATTACK, RED FOCUS ATTACK, dash — `crates/sf-engine/src/era_fight/what_if.rs:330`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Retsu × SF5 CE (what-if): the six specials with EX; super SHIN KIAIHOU; V-Skill SHORINJI PALM THRUST / RISING DRAGON KNEE; V-Trigger KIAI RENBU / RENKIKO; V-REVERSAL, V-SHIFT, V-SHIFT BREAK — `crates/sf-engine/src/era_fight/what_if.rs:143`, `crates/sf-engine/src/era_fight/sf5.rs:682`
- [ ] Retsu × SF6 (own style) specials: KIAI SHOT, TOBIGERI, RENKIKO; OD KIAI SHOT, OD TOBIGERI, OD RENKIKO — `crates/sf-engine/src/era_fight/sf6.rs:416`, `crates/sf-engine/src/era_fight/sf6.rs:432`
- [ ] Retsu × SF6 Super Arts: SHIN KIAIHOU, KIAI RENBU, TENCHI SHORINJI DROP — `crates/sf-engine/src/era_fight/sf6.rs:149`
- [ ] Retsu × SF6 system: DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; throw (generic) — `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Retsu × all other styles (WW, CE, Super, SFZ1/2/2A, SF3 NG/2I, SF4/SSF4/AE2012, SF5/AE, KESSEN): not available — `crates/sf-engine/src/era.rs:465` (`listed_revisions`)

#### Geki

- [ ] Fighter: Geki (1987 ROM move table `0x16bfc`) — `crates/sf-engine/src/roster.rs:125`
- [ ] Geki × 1987: normals LP MP HP LK MK HK; specials SHURIKEN, TELEPORT STRIKE — `crates/sf-engine/src/moves.rs:1178`, `crates/sf-engine/src/moves.rs:1190`
- [ ] Geki × SF1+: SHURIKEN, TELEPORT STRIKE; throw (generic, crosses) — `crates/sf-engine/src/moves.rs:1178`, `crates/sf-engine/src/combo/throw.rs:72`
- [ ] Geki × SF2 HF (what-if): SHURIKEN, UTSUSEMI, GEKI-ZAN, AIR SLASH, EXECUTION DROP, AIR UTSUSEMI, UTSUSEMI FEINT; no super; throw (generic) — `crates/sf-engine/src/era_fight/what_if.rs:157` (`GEKI`)
- [ ] Geki × SF2 ST (what-if): HF's list; Standard adds super MUGEN SHURIKEN — `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Geki × SFZ3 (what-if): the seven specials; A-ISM supers MUGEN SHURIKEN, BUSHIN MUSOU RENGE, YAMI SHIGURE; X-ISM first only; V-ISM CUSTOM COMBO; ALPHA COUNTER (A/V) — `crates/sf-engine/src/era_fight/what_if.rs:157`, `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Geki × SF3 3S (what-if): the seven specials, EX SHURIKEN FAN, EX GEKI-ZAN, EX AIR SLASH; one Super Art per loadout (the three above); PARRY, UNIVERSAL OVERHEAD — `crates/sf-engine/src/era_fight/what_if.rs:330`
- [ ] Geki × USF4 (what-if): specials with those EX versions; super MUGEN SHURIKEN; Ultra I BUSHIN MUSOU RENGE, Ultra II YAMI SHIGURE; FOCUS, RED FOCUS, dash — `crates/sf-engine/src/era_fight/what_if.rs:330`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Geki × SF5 CE (what-if): specials with EX; super MUGEN SHURIKEN; V-Skill UTSUSEMI FEINT / CLAW DIVE; V-Trigger NINPOU KAGEROU / SUBSTITUTION TELEPORT; V-REVERSAL, V-SHIFT, V-SHIFT BREAK — `crates/sf-engine/src/era_fight/what_if.rs:157`, `crates/sf-engine/src/era_fight/sf5.rs:682`
- [ ] Geki × SF6 (what-if): specials with OD SHURIKEN FAN, OD GEKI-ZAN, OD AIR SLASH; supers MUGEN SHURIKEN, BUSHIN MUSOU RENGE, YAMI SHIGURE; DRIVE IMPACT/PARRY/RUSH/REVERSAL — `crates/sf-engine/src/era_fight/what_if.rs:330`, `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Geki × all other styles (WW, CE, Super, SFZ1/2/2A, SF3 NG/2I, SF4/SSF4/AE2012, SF5/AE, KESSEN): not available — `crates/sf-engine/src/era.rs:465`

#### Joe

- [ ] Fighter: Joe (1987 ROM move table `0x1734c`) — `crates/sf-engine/src/roster.rs:128`
- [ ] Joe × 1987: normals LP MP HP LK MK HK; specials ROLLING SOBAT, DYNAMITE STRAIGHT — `crates/sf-engine/src/moves.rs:1205`, `crates/sf-engine/src/moves.rs:1217`
- [ ] Joe × SF1+: ROLLING SOBAT, DYNAMITE STRAIGHT; throw (generic, crosses) — `crates/sf-engine/src/moves.rs:1205`, `crates/sf-engine/src/combo/throw.rs:72`
- [ ] Joe × SF2 HF (what-if): SHOCKWAVE, ROLLING SOBAT, CORKSCREW CROSS, KNEE BASH, STEP HIGH KICK, FIST COMBINATION, DUCKING RUSH; no super; throw (generic) — `crates/sf-engine/src/era_fight/what_if.rs:174` (`JOE`)
- [ ] Joe × SF2 ST (what-if): HF's list; Standard adds super SUPER SOBAT RUSH — `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Joe × SFZ3 (what-if): the seven specials; A-ISM supers SUPER SOBAT RUSH, DOUBLE CYCLONE, FINAL DYNAMITE; X-ISM first only; V-ISM CUSTOM COMBO; ALPHA COUNTER (A/V) — `crates/sf-engine/src/era_fight/what_if.rs:174`, `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Joe × SF3 3S (what-if): the seven specials, EX SHOCKWAVE, EX ROLLING SOBAT, EX CORKSCREW CROSS, EX KNEE BASH, EX DUCKING RUSH; one Super Art per loadout; PARRY, UNIVERSAL OVERHEAD — `crates/sf-engine/src/era_fight/what_if.rs:330`
- [ ] Joe × USF4 (what-if): specials with EX; super SUPER SOBAT RUSH; Ultra I DOUBLE CYCLONE, Ultra II FINAL DYNAMITE; FOCUS, RED FOCUS, dash — `crates/sf-engine/src/era_fight/what_if.rs:330`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Joe × SF5 CE (what-if): specials with EX; super SUPER SOBAT RUSH; V-Skill DUCKING RUSH / KNEE BASH; V-Trigger FIST OF LEGEND / AMERICAN DREAM; V-REVERSAL, V-SHIFT, V-SHIFT BREAK — `crates/sf-engine/src/era_fight/what_if.rs:174`, `crates/sf-engine/src/era_fight/sf5.rs:682`
- [ ] Joe × SF6 (what-if): specials with OD versions of the five EX moves; supers SUPER SOBAT RUSH, DOUBLE CYCLONE, FINAL DYNAMITE; DRIVE IMPACT/PARRY/RUSH/REVERSAL — `crates/sf-engine/src/era_fight/what_if.rs:330`, `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Joe × all other styles (WW, CE, Super, SFZ1/2/2A, SF3 NG/2I, SF4/SSF4/AE2012, SF5/AE, KESSEN): not available — `crates/sf-engine/src/era.rs:465`

#### Gauges

- [ ] Life bar: the 1987 health bars (all styles) — `crates/sf-engine/src/fighter.rs:4020` (`draw_health`)
- [ ] Era vitality behind the bar: 960 sub-HP, with other totals for some fighters in SF3 to SF6 styles (e.g. Geki 912) — `crates/sf-engine/src/era_fight.rs:16` (`FULL_SUB_HP`), `crates/sf-engine/src/era_fight.rs:1479` (`era_max_sub_hp`)
- [ ] Gauge mode setting `gauge`: Era Default, No Gauges (Pure Footsies preset default), Unified Gauge — `crates/sf-engine/src/era.rs:253` (`GaugeMode`), `crates/sf-engine/src/config.rs:1286`
- [ ] Unified Gauge: one 3-stock "SUPER" meter replacing the era meters (also forced for Dramatic partners of different families) — `crates/sf-engine/src/era_fight.rs:1069` (`set_gauge_mode`), `crates/sf-engine/src/era_fight.rs:1555` (`era_gauge_mode`)
- [ ] No gauge: SF1, SF1+, SF2 WW/CE/HF/Super and native ST Old have none in Era Default — `crates/sf-engine/src/era_fight.rs:1069`
- [ ] SF2 ST Super meter: one stock (ST Standard, also what-if ST) — `crates/sf-engine/src/era_fight.rs:1069` (`set_gauge_mode`)
- [ ] SFZ Super meter: 3 stocks (SFZ1, SFZ2, SFZ2A, SFZ3 A-ISM) — `crates/sf-engine/src/era_fight.rs:1069`
- [ ] SFZ3 V-ISM meter: 2 stocks — `crates/sf-engine/src/era_fight.rs:1069`
- [ ] SFZ3 X-ISM meter: 1 stock (full gauge only) — `crates/sf-engine/src/era_fight.rs:1069`
- [ ] Custom Combo timer: the meter drains while the combo runs (SFZ3 V-ISM) — `crates/sf-engine/src/era_fight.rs:2276` (`era_begin_custom_combo`), `crates/sf-engine/src/era_fight.rs:740`
- [ ] (?) Evil Ryu Alpha 2 Custom Combo: separate draining "CUSTOM" row over the super row — `crates/sf-engine/src/era_fight.rs:740` (`gauge_with_trigger_timer`), `crates/sf-video/src/era_hud/signature.rs:180`
- [ ] SFZ3 Guard Power bar with guard crush (A/V 60, X 72; shrinks after a crush) — `crates/sf-engine/src/era_fight.rs:23` (`GUARD_POWER_STANDARD`), `crates/sf-engine/src/era_fight.rs:444` (`GuardPower::gauge_row`)
- [ ] SF3 Super Art gauge: bar length and stock count set by the chosen Art (NG/2I/3S); EX moves spend from it in 2I/3S — `crates/sf-engine/src/era_fight/sf3.rs:333` (`sf3_gauge`), `crates/sf-engine/src/era_fight/sf3.rs:44`
- [ ] SF4 Super meter: 4 stocks ("SUPER") — `crates/sf-engine/src/era_fight.rs:1069`
- [ ] SF4 Revenge gauge (Ultra) — `crates/sf-engine/src/era_fight/sf4.rs:101` (`revenge_row`), `crates/sf-engine/src/era_fight/sf4.rs:22` (`REVENGE_MAX`)
- [ ] SF5 EX / Critical Art meter: 3 stocks ("EX / CA") — `crates/sf-engine/src/era_fight.rs:1069`, `crates/sf-video/src/era_hud/signature.rs:180`
- [ ] SF5 V-Gauge: 2 or 3 stocks by fighter and trigger — `crates/sf-engine/src/era_fight/sf5.rs:182`, `crates/sf-engine/src/era_fight/sf5.rs:192` (`gauge_row`)
- [ ] SF5 V-Trigger timer: the V-Gauge row drains ("V-TRIGGER") — `crates/sf-engine/src/era_fight/sf5.rs:192`
- [ ] (?) SF5 White Life: recoverable health (no separate drawing found) — `crates/sf-engine/src/era_fight/sf5.rs:264` (`add_white`)
- [ ] SF6 Drive gauge: 6 stocks, greyed "BURNOUT" when emptied — `crates/sf-engine/src/era_fight/sf6.rs:35` (`FULL_DRIVE`), `crates/sf-engine/src/era_fight/sf6.rs:83` (`DriveState::row`)
- [ ] SF6 Super Art meter: 3 stocks ("SUPER ART") — `crates/sf-engine/src/era_fight.rs:1069`, `crates/sf-video/src/era_hud/signature.rs:180`
- [ ] SF KESSEN Super stocks: 2 / 1 / 3 by loadout (Versatile builds at half rate) — `crates/sf-engine/src/era.rs:185` (`kessen_ration`)
- ~~SF KESSEN Versatile stocks row: granted per round (Balanced 3 up to 5, Versatile 4 up to 6, Super 3 up to 3); nothing spends them — `crates/sf-engine/src/era.rs:185`, `crates/sf-engine/src/era_fight.rs:504` (`KessenState`)~~ *(struck, ruling 1: no move spends them)*
- [ ] SF KESSEN stun total and dizzy (limits 30/34/35, sway pose); no stun bar is drawn — `crates/sf-engine/src/era_fight/stun.rs:12` (`KESSEN_STUN_LIMITS`), `crates/sf-engine/src/fighter/kessen_stun.rs:105` (`kessen_dizzy_sway`)
- [ ] Shared team gauge in Dramatic fights (allies share super, Revenge, V and Drive) — `crates/sf-engine/src/era_fight.rs:1569` (`era_share_gauge`)
- [ ] Gauge art setting `GAUGE ART`: RULED, BLOCKS, PLATE — `crates/sf-video/src/era_hud.rs:163` (`GaugeArt`)
- [ ] Gauge layout setting `GAUGE LAYOUT`: CLASSIC, COMPACT — `crates/sf-video/src/era_hud.rs:211` (`GaugeLayout`)
- [ ] Per-era gauge colours, labels and emblems — `crates/sf-video/src/era_hud/signature.rs:9` (`GaugeKind`)
- [ ] Gauge effects: ready flash, pulse, drain trail, charge/discharge — `crates/sf-engine/src/front/fight/gauge_effects.rs:1`, `crates/sf-engine/src/era_fight/gauge_presentation.rs:8`
- [ ] Training `FILL METERS`: keeps every gauge resource full — `crates/sf-engine/src/config.rs:586` (`fill_meters`)
- [ ] (?) Training frame meter (startup/hit/block cells; a "meter" but not a resource) — `crates/sf-engine/src/overlay.rs:212` (`FrameMeterState`)

#### Questions raised here

- Should Ryu's Evil Ryu / Kage forms (Satsui awakening and the `--evil-ryu-*` / `--kage-*` developer flags) be listed here, with the bonus challenger Evil Ryu, or both? I listed them here marked (?); their move lists were taken from `front/moves.rs` and the era tables and are less closely checked than the rest.
- The doc comment in `combo/throw.rs` says throws are on in Definitive Overhaul and Pure Footsies; the preset code (`config.rs`) sets `throws: true` only for Definitive Overhaul and Custom. I followed the code; which is intended?
- Ryu's ST command normals (Collarbone Breaker, Solar Plexus Smasher) and the ST throws work in the fight code but do not appear in the move-list registry. Are they to be held as moves (I listed them)?
- The throw names in the `combo/throw.rs` doc ("shoulder, circle, hip, over-the-back, rear-shoulder") are not tied to fighters in code, so no per-fighter throw name is given for Retsu, Geki or Joe.
- SF KESSEN Versatile stocks are granted and drawn but no move spends them. Is the empty Versatile system part of the inventory?
- Whether Unified Gauge applies to SF1/SF1+ fighters (`set_gauge_mode` gives any fighter with era vitality 3 stocks) was not verified in play.
- What-if move lists are derived from reading `what_if.rs` with the family filters (`family_moves` keeps only system moves from the native kits); not verified by running.
- Era styles under Classic Competitive / Pure Footsies: `era_select_enabled` suggests they do not apply there; another section should confirm the preset rule.

### Fighters, part 2: Mike, Lee, Gen, Birdie

Reading notes for this section: a "what-if" style is one the fighter never had; it is offered only with the what-if styles setting on (`crates/sf-engine/src/config.rs:1206`, `what_if_styles`). Supers, EX/OD moves and most system moves also need a gauge (they drop out under No Gauges). The throw is a preset rule, not a style rule; it is repeated on each style line.

#### Mike

- [ ] Mike, a tournament fighter (ROM move table `0x170dc`, thirteen moves; reworked into a 1987 player table for human play) — `crates/sf-engine/src/roster.rs:127` (`TournamentFighter::move_table`), `crates/sf-engine/src/data_bank.rs:4063` (`mod mike`)
- [ ] Mike's throw: clinch grab and shove; victim lands in front, back input reverses the side — `art/recipes/mike.json:175` (`throw`), `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Mike 1987: standing normals: jab on LP and LK; straight on MP and MK; lunging hook on HP and HK — `crates/sf-engine/src/data_bank.rs:4202` (`mike::build`)
- [ ] Mike 1987: crouching normals: one ducking body punch on all six crouching punch and kick buttons (a low) — `crates/sf-engine/src/data_bank.rs:4206` (`DUCK_PUNCH_CROUCH`)
- [ ] Mike 1987: jumping punch buttons: jumping punch (straight up), downward jumping punch (forward and back jumps) — `crates/sf-engine/src/data_bank.rs:4316` (`apex_and_jumps`)
- [ ] Mike 1987: jumping kick buttons (all punches): jumping low jab (LK), jumping hook (MK), jumping double-fist hammer (HK) — `crates/sf-engine/src/data_bank.rs:4316` (`apex_and_jumps`)
- [ ] Mike 1987 style (`1987`) specials: BISON RUSH (QCF+P), IRON UPPER (forward, down, down-forward+P); no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1232` (`BISON RUSH`), `crates/sf-engine/src/moves.rs:1244` (`IRON UPPER`), `crates/sf-engine/src/era.rs:573` (`revisions`)
- [ ] Mike as the 1987 CPU opponent: his own four ROM attack routines, picked by the AI records — `crates/sf-engine/src/fighter.rs:302` (`0x4692e`..`0x46a78`)
- [ ] Mike SF1+ style: BISON RUSH, IRON UPPER, same six-button normals; no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1232`, `crates/sf-engine/src/era.rs:574` (`revisions`, `EraFamily::Sf1Plus`)
- [ ] Mike SF2 HF (what-if): MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); no super; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era.rs:471` (`listed_revisions`)
- [ ] Mike SF2 ST (what-if): MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); super CRAZY RUSH (Standard loadout only, none on Old); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Mike SFZ3 (what-if) specials: MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`)
- [ ] Mike SFZ3 (what-if) supers: A-ISM CRAZY RUSH, LETHAL KNOCKOUT, CRAZY RUSH FINAL; X-ISM CRAZY RUSH only; V-ISM none — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Mike SFZ3 (what-if) system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button) in A-ISM and V-ISM — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Mike SFZ3 (what-if) system: CUSTOM COMBO in V-ISM — `crates/sf-engine/src/moves.rs:1588` (`CUSTOM COMBO`), `crates/sf-engine/src/era_fight.rs:872` (`custom_combo_available`)
- [ ] Mike SF3 3S (what-if) specials: MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); EX MURDER STRAIGHT, EX WEAVING UPPER, EX ROLLING BLOW — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/what_if.rs:252` (`what_if_ex_spend`)
- [ ] Mike SF3 3S (what-if) supers by Super Art: CRAZY RUSH (I), LETHAL KNOCKOUT (II), CRAZY RUSH FINAL (III); system PARRY!, UNIVERSAL OVERHEAD!; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/sf3.rs:385` (`sf3_active_moves`)
- [ ] Mike USF4 (what-if) specials: MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); EX MURDER STRAIGHT, EX WEAVING UPPER, EX ROLLING BLOW — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`)
- [ ] Mike USF4 (what-if) supers and system: CRAZY RUSH (Super), LETHAL KNOCKOUT (Ultra I), CRAZY RUSH FINAL (Ultra II); FOCUS ATTACK, RED FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Mike SF5 CE (what-if) specials: MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); EX MURDER STRAIGHT, EX WEAVING UPPER, EX ROLLING BLOW; Critical Art CRAZY RUSH — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/what_if.rs:330` (`what_if_moves`)
- [ ] Mike SF5 CE (what-if) V-system: V-Skill DUCKING SWAY or IRON UPPER; V-Trigger POWER RUSH or LETHAL KNOCKOUT; V-REVERSAL; V-SHIFT; V-SHIFT BREAK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Mike SF6 (what-if) specials: MURDER STRAIGHT (QCF+P), WEAVING UPPER (DP+P), ROLLING BLOW (QCB+P), DUCKING SWAY (QCB+K); OD MURDER STRAIGHT, OD WEAVING UPPER, OD ROLLING BLOW — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`)
- [ ] Mike SF6 (what-if) supers and system: CRAZY RUSH, LETHAL KNOCKOUT, CRAZY RUSH FINAL; DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:188` (`MIKE`), `crates/sf-engine/src/era_fight/sf6.rs:369` (`sf6_active_moves`)
- [ ] Mike: no SF2 WW/CE/Super, SFZ1/2/2A, SF3 NG/2I, SF4/SSF4/AE2012, SF5/SF5 AE or SF KESSEN — `crates/sf-engine/src/era.rs:465` (`listed_revisions`), `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

#### Lee

- [ ] Lee, a tournament fighter (ROM move table `0x175bc`; reworked into a 1987 player table for human play) — `crates/sf-engine/src/roster.rs:129` (`TournamentFighter::move_table`), `crates/sf-engine/src/data_bank.rs:4387` (`mod lee`)
- [ ] Lee's throw: over-the-back throw; victim crosses to the other side — `art/recipes/lee.json:250` (`throw`), `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Lee 1987: standing punches: palm strike (LP), straight (MP), lunge punch (HP) — `crates/sf-engine/src/data_bank.rs:4545` (`lee::build`)
- [ ] Lee 1987: standing kicks: side kick (LK and MK), stepping high kick (HK) — `crates/sf-engine/src/data_bank.rs:4547` (`lee::build`)
- [ ] Lee 1987: crouching normals: crouching punch (all three punches), crouching kick (LK and MK), sweep (HK) — `crates/sf-engine/src/data_bank.rs:4551`, `crates/sf-engine/src/data_bank.rs:4567`, `crates/sf-engine/src/data_bank.rs:4547` (`SWEEP`)
- [ ] Lee 1987: jumping punches: jumping punch (straight up), downward jumping punch (diagonal jumps) — `crates/sf-engine/src/data_bank.rs:4717` (`apex_and_jumps`)
- [ ] Lee 1987: jumping kicks: jump kick (straight up LK/MK), straight-up high kick (straight up HK), forward and back flying kicks (diagonal jumps, any kick) — `crates/sf-engine/src/data_bank.rs:4720` (`apex_and_jumps`)
- [ ] Lee 1987 style (`1987`) specials: ZESSHOUOHKEN (QCF+P), DOUBLE KICK (QCB+K); no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1259` (`ZESSHOUOHKEN`), `crates/sf-engine/src/moves.rs:1271` (`DOUBLE KICK`), `crates/sf-engine/src/fighter/command_normals.rs:63` (`command_normal_style`)
- [ ] Lee as the 1987 CPU opponent: his own nine ROM attack routines, picked by the AI records — `crates/sf-engine/src/fighter.rs:318` (`0x46e56`..`0x471c6`)
- [ ] Lee SF1+ style specials: ZESSHOUOHKEN, DOUBLE KICK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1259`, `crates/sf-engine/src/moves.rs:1271`
- [ ] Lee SF1+ style command normal: KNEE UP KICK (forward+HK in a straight-up or back jump) — `crates/sf-engine/src/moves.rs:1477` (`KNEE UP KICK`), `crates/sf-engine/src/fighter/command_normals.rs:181`
- [ ] Lee SF1+ style command normal: DIVE KICK (down+MK in any jump) — `crates/sf-engine/src/moves.rs:1491` (`DIVE KICK`), `crates/sf-engine/src/fighter/command_normals.rs:184`
- [ ] Lee SF2 HF (what-if): OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; no super; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/fighter/command_normals.rs:63` (`command_normal_style`)
- [ ] Lee SF2 ST (what-if): OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; super HUNDRED SPEARS (Standard loadout only, none on Old); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Lee SFZ3 (what-if) specials: OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`)
- [ ] Lee SFZ3 (what-if) supers: A-ISM HUNDRED SPEARS, FIERY BREATH, ONE MAN ARMY; X-ISM HUNDRED SPEARS only; V-ISM none — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Lee SFZ3 (what-if) system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button) in A-ISM and V-ISM — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Lee SFZ3 (what-if) system: CUSTOM COMBO in V-ISM — `crates/sf-engine/src/moves.rs:1588` (`CUSTOM COMBO`), `crates/sf-engine/src/era_fight.rs:872` (`custom_combo_available`)
- [ ] Lee SF3 3S (what-if) specials: OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; EX OPEN CANVAS PUNCH, EX OPEN CANVAS KICK, EX UPWARD LANCE, EX HURRICANE KICK, EX FIREWATER — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/what_if.rs:252` (`what_if_ex_spend`)
- [ ] Lee SF3 3S (what-if) supers by Super Art: HUNDRED SPEARS (I), FIERY BREATH (II), ONE MAN ARMY (III); system PARRY!, UNIVERSAL OVERHEAD!; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/sf3.rs:385` (`sf3_active_moves`)
- [ ] Lee USF4 (what-if) specials: OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; EX OPEN CANVAS PUNCH, EX OPEN CANVAS KICK, EX UPWARD LANCE, EX HURRICANE KICK, EX FIREWATER — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`)
- [ ] Lee USF4 (what-if) supers and system: HUNDRED SPEARS (Super), FIERY BREATH (Ultra I), ONE MAN ARMY (Ultra II); FOCUS ATTACK, RED FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Lee SF5 CE (what-if) specials: OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; EX OPEN CANVAS PUNCH, EX OPEN CANVAS KICK, EX UPWARD LANCE, EX HURRICANE KICK, EX FIREWATER; Critical Art HUNDRED SPEARS — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/what_if.rs:330` (`what_if_moves`)
- [ ] Lee SF5 CE (what-if) V-system: V-Skill SUNRIDER or FIREWATER; V-Trigger FIERY BREATH or ONE MAN ARMY; V-REVERSAL; V-SHIFT; V-SHIFT BREAK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Lee SF6 (what-if) specials: OPEN CANVAS PUNCH (QCF+P), OPEN CANVAS KICK (QCF+K), UPWARD LANCE (DP+K), HURRICANE KICK (QCB+K), FIREWATER (charge back, forward+P), STAB KICK (back, down, down-back+K); command normals KNEE UP KICK, DIVE KICK; OD OPEN CANVAS PUNCH, OD OPEN CANVAS KICK, OD UPWARD LANCE, OD HURRICANE KICK, OD FIREWATER — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`)
- [ ] Lee SF6 (what-if) supers and system: HUNDRED SPEARS, FIERY BREATH, ONE MAN ARMY; DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if.rs:199` (`LEE`), `crates/sf-engine/src/era_fight/sf6.rs:369` (`sf6_active_moves`)
- [ ] Lee: no SF2 WW/CE/Super, SFZ1/2/2A, SF3 NG/2I, SF4/SSF4/AE2012, SF5/SF5 AE or SF KESSEN — `crates/sf-engine/src/era.rs:465` (`listed_revisions`), `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

#### Gen

- [ ] Gen, a tournament fighter (ROM move table `0x1782c`; reworked into a 1987 player table for human play) — `crates/sf-engine/src/roster.rs:130` (`TournamentFighter::move_table`), `crates/sf-engine/src/data_bank.rs:4840` (`mod gen`)
- [ ] Gen's throw: palm throw (grab, spin, palm strike to the back); victim lands in front, back input reverses the side — `art/recipes/gen.json:235` (`throw`), `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Gen's Mantis stance (the default stance, in styles that have stances) — `crates/sf-engine/src/alpha.rs:5` (`Stance::Mantis`)
- [ ] Gen's Crane stance: its own idle pose, hopping walks and crouch (SFZ, SF4 and what-if styles only) — `crates/sf-engine/src/data_bank/alpha_gen.rs:13` (`CRANE_WALK_FORWARD`), `crates/sf-engine/src/fighter.rs:7821` (`gen_in_crane`)
- [ ] Gen 1987: standing punches: jab (LP), straight (MP and HP) — `crates/sf-engine/src/data_bank.rs:4976`, `crates/sf-engine/src/data_bank.rs:4992` (`gen::build`)
- [ ] Gen 1987: standing kicks: low kick (LK), front kick (MK and HK) — `crates/sf-engine/src/data_bank.rs:4996`, `crates/sf-engine/src/data_bank.rs:4992`
- [ ] Gen 1987: crouching normals: crouching punch (all three punches), crouching kick (LK and MK), rolling low kick (HK) — `crates/sf-engine/src/data_bank.rs:5013`, `crates/sf-engine/src/data_bank.rs:5029`, `crates/sf-engine/src/data_bank.rs:4992` (`SWEEP`)
- [ ] Gen 1987: jumping punches: jumping punch (straight up), downward jumping punch (diagonal jumps) — `crates/sf-engine/src/data_bank.rs:5183` (`apex_and_jumps`)
- [ ] Gen 1987: jumping kicks: low jump kick (straight up LK/MK), two-stage high kick (straight up HK), forward and back flying kicks (diagonal jumps) — `crates/sf-engine/src/data_bank.rs:5186` (`apex_and_jumps`)
- [ ] Gen 1987 style (`1987`) specials: HYAKURENKO (QCF+P), GEKIRO (forward, down, down-forward+P); no stances, no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1286` (`HYAKURENKO`), `crates/sf-engine/src/moves.rs:1298` (`GEKIRO`)
- [ ] Gen as the 1987 CPU opponent: his own eight ROM attack routines, picked by the AI records — `crates/sf-engine/src/fighter.rs:329` (`0x47234`..`0x47536`)
- [ ] Gen SF1+ style: HYAKURENKO, GEKIRO; no stances, no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1286`, `crates/sf-engine/src/moves.rs:1298`
- [ ] Gen SFZ2, Mantis stance: GEKIROU (DP+K; more kick presses are read), HYAKU RENKOU (mash P); supers ZAN'EI, SHITENSHUU; SWITCH TO CRANE (KKK); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`), `crates/sf-engine/src/era_fight.rs:972` (`replaces_special`)
- [ ] Gen SFZ2, Crane stance: JASEN (charge back, forward+P), OUGA (charge down, up+K); supers JAKOUHA, KOUGA (air); SWITCH TO MANTIS (PPP); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`)
- [ ] Gen SFZ2 system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button)  — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Gen SFZ2A, Mantis stance: GEKIROU (DP+K; more kick presses are read), HYAKU RENKOU (mash P); supers ZAN'EI, SHITENSHUU; SWITCH TO CRANE (KKK); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`), `crates/sf-engine/src/era_fight.rs:972` (`replaces_special`)
- [ ] Gen SFZ2A, Crane stance: JASEN (charge back, forward+P), OUGA (charge down, up+K); supers JAKOUHA, KOUGA (air); SWITCH TO MANTIS (PPP); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`)
- [ ] Gen SFZ2A system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button)  — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Gen SFZ3, Mantis stance: GEKIROU (DP+K; more kick presses are read), HYAKU RENKOU (mash P); supers ZAN'EI, SHITENSHUU; SWITCH TO CRANE (KKK); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`), `crates/sf-engine/src/era_fight.rs:972` (`replaces_special`)
- [ ] Gen SFZ3, Crane stance: JASEN (charge back, forward+P), OUGA (charge down, up+K); supers JAKOUHA, KOUGA (air); SWITCH TO MANTIS (PPP); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`)
- [ ] Gen SFZ3 system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button) in A-ISM and V-ISM — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Gen SFZ3 X-ISM: GEKIROU, HYAKU RENKOU and ZAN'EI only; no stance switch, no Alpha Counter — `crates/sf-engine/src/era_fight/alpha_moves.rs:288` (`GEN`, `no_x`)
- [ ] Gen SFZ3 V-ISM: GEKIROU, HYAKU RENKOU, JASEN, OUGA, both stance switches, CUSTOM COMBO; no supers — `crates/sf-engine/src/era_fight/alpha_moves.rs:288`, `crates/sf-engine/src/moves.rs:1588` (`CUSTOM COMBO`), `crates/sf-engine/src/era_fight.rs:872` (`custom_combo_available`)
- [ ] Gen SF4, Mantis stance: HYAKURENKO (mash P), GEKIRO (DP+K), EX GEKIRO; CRANE STANCE (KKK); super ZAN'EI, Ultra ZETSUEI — `crates/sf-engine/src/era_fight/sf4.rs:328` (`GEN_MANTIS`)
- [ ] Gen SF4, Crane stance: JASEN (charge back, forward+P), EX JASEN, OGA (charge down, up+K), EX OGA; MANTIS STANCE (PPP); super JYAKOHA, Ultra RYUKOHA — `crates/sf-engine/src/era_fight/sf4.rs:336` (`GEN_CRANE`)
- [ ] Gen SF4 system: FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Gen SSF4, Mantis stance: HYAKURENKO (mash P), GEKIRO (DP+K), EX GEKIRO; CRANE STANCE (KKK); super ZAN'EI, Ultra I ZETSUEI, Ultra II SHITENKETSU — `crates/sf-engine/src/era_fight/sf4.rs:328` (`GEN_MANTIS`)
- [ ] Gen SSF4, Crane stance: JASEN (charge back, forward+P), EX JASEN, OGA (charge down, up+K), EX OGA; MANTIS STANCE (PPP); super JYAKOHA, Ultra I RYUKOHA, Ultra II TEIGA (air) — `crates/sf-engine/src/era_fight/sf4.rs:336` (`GEN_CRANE`)
- [ ] Gen SSF4 system: FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Gen AE2012, Mantis stance: HYAKURENKO (mash P), GEKIRO (DP+K), EX GEKIRO; CRANE STANCE (KKK); super ZAN'EI, Ultra I ZETSUEI, Ultra II SHITENKETSU — `crates/sf-engine/src/era_fight/sf4.rs:328` (`GEN_MANTIS`)
- [ ] Gen AE2012, Crane stance: JASEN (charge back, forward+P), EX JASEN, OGA (charge down, up+K), EX OGA; MANTIS STANCE (PPP); super JYAKOHA, Ultra I RYUKOHA, Ultra II TEIGA (air) — `crates/sf-engine/src/era_fight/sf4.rs:336` (`GEN_CRANE`)
- [ ] Gen AE2012 system: FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Gen USF4, Mantis stance: HYAKURENKO (mash P), GEKIRO (DP+K), EX GEKIRO; CRANE STANCE (KKK); super ZAN'EI, Ultra I ZETSUEI, Ultra II SHITENKETSU — `crates/sf-engine/src/era_fight/sf4.rs:328` (`GEN_MANTIS`)
- [ ] Gen USF4, Crane stance: JASEN (charge back, forward+P), EX JASEN, OGA (charge down, up+K), EX OGA; MANTIS STANCE (PPP); super JYAKOHA, Ultra I RYUKOHA, Ultra II TEIGA (air) — `crates/sf-engine/src/era_fight/sf4.rs:336` (`GEN_CRANE`)
- [ ] Gen USF4 system: FOCUS ATTACK, RED FOCUS ATTACK (Ultra Double loadout also available); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf4.rs:372` (`sf4_active_moves`)
- [ ] Gen SF2 HF (what-if), Mantis: HYAKU RENKOU (mash P), GEKIROU (DP+K), SWITCH TO CRANE (KKK), plus GEKIRO (1987, DP+P) (?); no super; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:31` (`GEN_MANTIS`)
- [ ] Gen SF2 HF (what-if), Crane: JASEN (charge back, forward+P), OUGA (charge down, up+K), SWITCH TO MANTIS (PPP), plus HYAKURENKO and GEKIRO (1987) (?); no super; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:36` (`GEN_CRANE`)
- [ ] Gen SF2 ST (what-if), Mantis: HYAKU RENKOU (mash P), GEKIROU (DP+K), SWITCH TO CRANE (KKK), plus GEKIRO (1987, DP+P) (?); super ZAN'EI (Standard loadout only); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:31` (`GEN_MANTIS`), `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Gen SF2 ST (what-if), Crane: JASEN (charge back, forward+P), OUGA (charge down, up+K), SWITCH TO MANTIS (PPP), plus HYAKURENKO and GEKIRO (1987) (?); super ZAN'EI (Standard loadout only); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:36` (`GEN_CRANE`), `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Gen SF3 3S (what-if), Mantis: HYAKU RENKOU (mash P), GEKIROU (DP+K), SWITCH TO CRANE (KKK), plus GEKIRO (1987, DP+P) (?); EX GEKIROU — `crates/sf-engine/src/era_fight/what_if_others.rs:31` (`GEN_MANTIS`)
- [ ] Gen SF3 3S (what-if), Crane: JASEN (charge back, forward+P), OUGA (charge down, up+K), SWITCH TO MANTIS (PPP), plus HYAKURENKO and GEKIRO (1987) (?); EX JASEN, EX OUGA — `crates/sf-engine/src/era_fight/what_if_others.rs:36` (`GEN_CRANE`)
- [ ] Gen SF3 3S (what-if) supers and system: ZAN'EI (I), SHITENSHUU (II), GENEI-JIN (III, timed install); PARRY!, UNIVERSAL OVERHEAD!; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:52` (`GEN_MANTIS_SF3`), `crates/sf-engine/src/era_fight/sf3.rs:385` (`sf3_active_moves`)
- [ ] Gen SF5 CE (what-if), Mantis: HYAKU RENKOU (mash P), GEKIROU (DP+K), SWITCH TO CRANE (KKK), plus GEKIRO (1987, DP+P) (?); EX GEKIROU — `crates/sf-engine/src/era_fight/what_if_others.rs:31` (`GEN_MANTIS`)
- [ ] Gen SF5 CE (what-if), Crane: JASEN (charge back, forward+P), OUGA (charge down, up+K), SWITCH TO MANTIS (PPP), plus HYAKURENKO and GEKIRO (1987) (?); EX JASEN, EX OUGA — `crates/sf-engine/src/era_fight/what_if_others.rs:36` (`GEN_CRANE`)
- [ ] Gen SF5 CE (what-if) supers and V-system: Critical Art ZAN'EI; V-Skill SOU-RYU or KI-RYU; V-Trigger ZETSUEI or SHITENKETSU; V-REVERSAL; V-SHIFT; V-SHIFT BREAK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:44` (`gen_kit`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Gen SF6 (what-if), Mantis: HYAKU RENKOU (mash P), GEKIROU (DP+K), SWITCH TO CRANE (KKK), plus GEKIRO (1987, DP+P) (?); OD GEKIROU — `crates/sf-engine/src/era_fight/what_if_others.rs:31` (`GEN_MANTIS`)
- [ ] Gen SF6 (what-if), Crane: JASEN (charge back, forward+P), OUGA (charge down, up+K), SWITCH TO MANTIS (PPP), plus HYAKURENKO and GEKIRO (1987) (?); OD JASEN, OD OUGA — `crates/sf-engine/src/era_fight/what_if_others.rs:36` (`GEN_CRANE`)
- [ ] Gen SF6 (what-if) supers and system: ZAN'EI, SHITENSHUU, RYUKOHA; DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:54` (`GEN_MANTIS_KIT`), `crates/sf-engine/src/era_fight/sf6.rs:369` (`sf6_active_moves`)
- [ ] Gen: no SF2 WW/CE/Super, SFZ1, SF3 NG/2I, SF5/SF5 AE or SF KESSEN — `crates/sf-engine/src/era.rs:465` (`listed_revisions`), `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

#### Birdie

- [ ] Birdie, a tournament fighter (ROM move table `0x17a9c`; reworked into a 1987 player table for human play) — `crates/sf-engine/src/roster.rs:131` (`TournamentFighter::move_table`), `crates/sf-engine/src/data_bank.rs:5266` (`mod birdie`)
- [ ] Birdie's throw: two-handed head slam in front; back input reverses the side — `art/recipes/birdie.json:251` (`throw`), `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Birdie 1987: standing punches: jab (LP), hook (MP), double-fist hammer (HP) — `crates/sf-engine/src/data_bank.rs:5413`, `crates/sf-engine/src/data_bank.rs:5431` (`birdie::build`)
- [ ] Birdie 1987: standing kicks: low kick (LK and MK), high kick (HK) — `crates/sf-engine/src/data_bank.rs:5431`, `crates/sf-engine/src/data_bank.rs:5435`
- [ ] Birdie 1987: crouching normals: crouching punch (all three punches), crouching kick (LK and MK), sweep (HK) — `crates/sf-engine/src/data_bank.rs:5456`, `crates/sf-engine/src/data_bank.rs:5472`, `crates/sf-engine/src/data_bank.rs:5486`
- [ ] Birdie 1987: jumping punches: jumping punch (straight up), forward and back diving punches — `crates/sf-engine/src/data_bank.rs:5601` (`apex_and_jumps`)
- [ ] Birdie 1987: jumping kicks: jump kick (straight up LK/MK), high jump kick (straight up HK), downward diagonal jump kick (forward and back) — `crates/sf-engine/src/data_bank.rs:5604` (`apex_and_jumps`)
- [ ] Birdie 1987 style (`1987`) specials: BULL HEAD (QCF+P), BULL HORN (QCB+K); no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1313` (`BULL HEAD`), `crates/sf-engine/src/moves.rs:1325` (`BULL HORN`)
- [ ] Birdie as the 1987 CPU opponent: his own eight ROM attack routines, picked by the AI records — `crates/sf-engine/src/fighter.rs:339` (`0x475a4`..`0x478a6`)
- [ ] Birdie SF1+ style: BULL HEAD, BULL HORN; no command normals; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/moves.rs:1313`, `crates/sf-engine/src/moves.rs:1325`
- [ ] Birdie SFZ1 specials and supers: BULL HEAD (charge back, forward+P), BULL HORN (hold and release two buttons), MURDERER CHAIN (spin+P); supers THE BIRDIE, BULL REVENGER; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:249` (`BIRDIE`)
- [ ] Birdie SFZ1 system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button)  — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Birdie SFZ2 specials and supers: BULL HEAD (charge back, forward+P), BULL HORN (hold and release two buttons), MURDERER CHAIN (spin+P), BANDIT CHAIN (spin+K); supers THE BIRDIE, BULL REVENGER; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:249` (`BIRDIE`)
- [ ] Birdie SFZ2 system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button)  — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Birdie SFZ2A specials and supers: BULL HEAD (charge back, forward+P), BULL HORN (hold and release two buttons), MURDERER CHAIN (spin+P), BANDIT CHAIN (spin+K); supers THE BIRDIE, BULL REVENGER; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:249` (`BIRDIE`)
- [ ] Birdie SFZ2A system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button)  — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Birdie SFZ3 specials and supers: BULL HEAD (charge back, forward+P), BULL HORN (hold and release two buttons), MURDERER CHAIN (spin+P), BANDIT CHAIN (spin+K); supers THE BIRDIE, BULL REVENGER (A-ISM); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/alpha_moves.rs:249` (`BIRDIE`)
- [ ] Birdie SFZ3 system: ALPHA COUNTER (P), ALPHA COUNTER (K) (back, down-back, down + button) in A-ISM and V-ISM — `crates/sf-engine/src/moves.rs:1608` (`ALPHA COUNTER (P)`), `crates/sf-engine/src/era_fight.rs:1111` (`alpha_counter_enabled`)
- [ ] Birdie SFZ3 X-ISM: BULL HEAD, BULL HORN, MURDERER CHAIN, BANDIT CHAIN and THE BIRDIE only; no Alpha Counter — `crates/sf-engine/src/era_fight/alpha_moves.rs:249`
- [ ] Birdie SFZ3 V-ISM: the four specials and CUSTOM COMBO; no supers — `crates/sf-engine/src/era_fight/alpha_moves.rs:249`, `crates/sf-engine/src/moves.rs:1588` (`CUSTOM COMBO`), `crates/sf-engine/src/era_fight.rs:872` (`custom_combo_available`)
- [ ] Birdie SF5 specials and Critical Art: BULL HEAD, BULL HORN; EX BULL HEAD, EX HANGING CHAIN; Critical Art SKIP TO MY CHAIN; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf5.rs:362` (`BIRDIE_EX`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`), `crates/sf-engine/src/moves.rs:1313`
- [ ] Birdie SF5 V-system: BREAK TIME, ENJOY TIME, PEPPER POT (V-Reversal) — `crates/sf-engine/src/era_fight/sf5.rs:421` (`skill`), `crates/sf-engine/src/era_fight/sf5.rs:446` (`trigger`), `crates/sf-engine/src/era_fight/sf5.rs:500` (`reversal`)
- [ ] Birdie SF5 AE specials and Critical Art: BULL HEAD, BULL HORN; EX BULL HEAD, EX HANGING CHAIN; Critical Art SKIP TO MY CHAIN; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf5.rs:362` (`BIRDIE_EX`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Birdie SF5 AE V-system: BREAK TIME; ENJOY TIME or BIRDIE TIME (with BULL CAPTURE and BULL SWING follow-ups); PEPPER POT — `crates/sf-engine/src/era_fight/sf5.rs:446` (`trigger`), `crates/sf-engine/src/era_fight/sf5.rs:468` (`trigger_follow_up`)
- [ ] Birdie SF5 CE specials and Critical Art: BULL HEAD, BULL HORN; EX BULL HEAD, EX HANGING CHAIN; Critical Art SKIP TO MY CHAIN; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/sf5.rs:362` (`BIRDIE_EX`), `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Birdie SF5 CE V-system: BREAK TIME or CHEWING TIME; ENJOY TIME or BIRDIE TIME (BULL CAPTURE, BULL SWING); PEPPER POT; V-SHIFT; BULL CRUSH (V-Shift Break) — `crates/sf-engine/src/era_fight/sf5.rs:421` (`skill`), `crates/sf-engine/src/era_fight/sf5.rs:468`, `crates/sf-engine/src/era_fight/sf5.rs:510` (`shift_break`)
- [ ] Birdie's Break Time snacks, picked by direction: donut, banana, can; banana peel or can is left on the floor — `crates/sf-engine/src/era_fight/sf5.rs:141` (`BreakFood`), `crates/sf-engine/src/data_bank.rs:313`, `crates/sf-engine/src/fighter.rs:1883`
- [ ] Birdie SF2 HF (what-if): BULL HEAD (charge back, forward+P), BULL HORN (release), MURDERER CHAIN (spin+P), BAD HAMMER (down-forward+P), HANGING CHAIN (QCF+K); no super; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:57` (`BIRDIE_SPECIALS`)
- [ ] Birdie SF2 ST (what-if): BULL HEAD (charge back, forward+P), BULL HORN (release), MURDERER CHAIN (spin+P), BAD HAMMER (down-forward+P), HANGING CHAIN (QCF+K); super THE BIRDIE (Standard loadout only); THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:57` (`BIRDIE_SPECIALS`), `crates/sf-engine/src/era_fight/what_if_others.rs:65` (`BIRDIE_KIT`)
- [ ] Birdie SF3 3S (what-if) specials: BULL HEAD (charge back, forward+P), BULL HORN (release), MURDERER CHAIN (spin+P), BAD HAMMER (down-forward+P), HANGING CHAIN (QCF+K); EX BULL HEAD, EX MURDERER CHAIN, EX HANGING CHAIN — `crates/sf-engine/src/era_fight/what_if_others.rs:57` (`BIRDIE_SPECIALS`)
- [ ] Birdie SF3 3S (what-if) supers and system: THE BIRDIE (I), BULL REVENGER (II), BAD SPRAY (III); PARRY!, UNIVERSAL OVERHEAD!; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:65` (`BIRDIE_KIT`), `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Birdie USF4 (what-if) specials: BULL HEAD (charge back, forward+P), BULL HORN (release), MURDERER CHAIN (spin+P), BAD HAMMER (down-forward+P), HANGING CHAIN (QCF+K); EX BULL HEAD, EX MURDERER CHAIN, EX HANGING CHAIN — `crates/sf-engine/src/era_fight/what_if_others.rs:57` (`BIRDIE_SPECIALS`)
- [ ] Birdie USF4 (what-if) supers and system: BAD SPRAY (Super), THE BIRDIE (Ultra I), BULL REVENGER (Ultra II); FOCUS ATTACK, RED FOCUS ATTACK; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:71` (`BIRDIE_SF4`), `crates/sf-engine/src/era_fight/sf4.rs:372`
- [ ] Birdie SF6 (what-if) specials: BULL HEAD (charge back, forward+P), BULL HORN (release), MURDERER CHAIN (spin+P), BAD HAMMER (down-forward+P), HANGING CHAIN (QCF+K); OD BULL HEAD, OD MURDERER CHAIN, OD HANGING CHAIN — `crates/sf-engine/src/era_fight/what_if_others.rs:57` (`BIRDIE_SPECIALS`)
- [ ] Birdie SF6 (what-if) supers and system: THE BIRDIE, BULL REVENGER, SKIP TO MY CHAIN; DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL; THROW (close Forward/Back + HP/HK, presets with `throws` on) — `crates/sf-engine/src/era_fight/what_if_others.rs:75` (`BIRDIE_SF6`), `crates/sf-engine/src/era_fight/sf6.rs:369`
- [ ] Birdie: no SF2 WW/CE/Super, SF3 NG/2I, SF4/SSF4/AE2012 or SF KESSEN — `crates/sf-engine/src/era.rs:465` (`listed_revisions`), `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

#### Questions raised here

- Throws and Pure Footsies: the module doc of `crates/sf-engine/src/combo/throw.rs:8` says `throws` is on in Definitive Overhaul and Pure Footsies, but the toggle table has `throws: false` for `PureFootsies1987Plus` (`crates/sf-engine/src/config.rs:445`). Which is intended?
- The pause MOVES list shows no throw rows for these four (throw rows are added only for Evil Ryu, `crates/sf-engine/src/front/moves.rs:329`). Should the throw lines be held as content anyway? (Listed here.)
- Gen what-if styles: the move-list code drops a 1987 special only when a what-if move shares its slot, name or input, so GEKIRO (and, in Crane, HYAKURENKO) appear to stay alongside the what-if kit (`crates/sf-engine/src/moves.rs:1542`, `tournament_move_list`). Marked "(?)"; not verified by running. The same reading suggests the 1987 specials also stay listed in Gen's SF4 Crane stance.
- Birdie SF5/AE/CE list EX HANGING CHAIN but no plain HANGING CHAIN, and no MURDERER CHAIN. Listed as the code has it.
- SF5 and USF4 what-if V-Trigger and system names such as V-REVERSAL and V-SHIFT BREAK are generic placeholders in code for Mike, Lee and Gen. Listed as spelled.
- The 1987 normals have no move names in code; the names here are the plain descriptions from the builder comments and catalogue pose names.
- "1987" style for these four uses the reworked player table (human play); the CPU opponent uses the ROM streams. Does the inventory count these as one content item or two? (Both listed.)

### Fighters, part 3: Eagle, Adon, Sagat, bonus challengers, the 40-slot roster

Notes for reading this section (not tickable):

- Move names are as the code spells them. Inputs: QCF = down, down-forward, forward; QCB = down, down-back, back; DP = forward, down, down-forward; RDP = back, down, down-back; HCF/HCB = half circle forward/back; QCF2/QCB2 = the motion twice; P/K = punch/kick.
- Eagle, Adon and Sagat cannot be picked under Faithful 1987. They need their 1987 player table built from the art pack (`crates/sf-engine/src/front/select.rs:213` and the `allowed` function below it; `crates/sf-engine/src/data_bank.rs:1218`).
- Supers, EX/OD moves, system moves and follow-ups that cost meter need a gauge (Era Default or Unified; No Gauges removes them) (`crates/sf-engine/src/era_fight.rs:1078`).
- What-if styles show only with the `what_if_styles` setting (on in Definitive Overhaul) (`crates/sf-engine/src/era.rs:436`, `listed_families`).
- Every style below also has the fighter's normals (listed under the 1987 line). Every style except 1987 has his throw when the `throws` toggle is on (`crates/sf-engine/src/fighter.rs:10477`, `try_throw`).

#### Eagle

- [ ] Eagle, tournament fighter, ROM move table 0x17d0c — `crates/sf-engine/src/roster.rs:132` (`TournamentFighter::Eagle`)
- [ ] Eagle 1987 style, specials: MANCHESTER BLACK (QCF+P), ST. ANDREW'S GREEN (QCB+K); no command normals, no throw — `crates/sf-engine/src/moves.rs:1340` (`REGISTRY`), `crates/sf-engine/src/moves.rs:1558`
- [ ] Eagle 1987 standing normals: LP and LK stick jab, MP low stick thrust, HP spinning sticks, MK rising stick strike, HK two-stick smash — `crates/sf-engine/src/data_bank.rs:5654` (`mod eagle`), `crates/sf-engine/src/data_bank.rs:5920`
- [ ] Eagle 1987 crouching normals: punches (all strengths) low stick thrust, LK/MK crouching stick sweep, HK crouching stick uppercut; crouch, standing and crouching block — `crates/sf-engine/src/data_bank.rs:5640` (doc comment and `eagle::build`)
- [ ] Eagle 1987 jumping normals: stick punches (neutral high strike, forward/back jab), stick kicks (neutral poke, forward/back swing), heavy kicks are the 1987 leaping stick strikes — `crates/sf-engine/src/data_bank.rs:6103`
- [ ] Eagle SF1+ style: MANCHESTER BLACK, ST. ANDREW'S GREEN, plus command normals TWO STICK THRUST (down-forward+HP) and DIVE THRUST (jump, down+HP) — `crates/sf-engine/src/moves.rs:1448` (`COMMAND_NORMALS`), `crates/sf-engine/src/moves.rs:1462`
- [ ] Eagle throw: the stick hook (hooks a stick behind the neck and flings the opponent over) — `art/recipes/eagle.json:247` (`"throw"`)
- [ ] Eagle has no SF2 canon style; what-if SF2 HF: CLOBBERING (HCF+P), MANCHESTER BLACK (QCB+P), CANTERBURY BLUE (QCF+P), OXFORD RED (HCF+K), LIVERPOOL WHITE (QCB+K, overhead), ST ANDREWS GREEN (DP+P, counter with riposte); TWO STICK THRUST, DIVE THRUST; no super — `crates/sf-engine/src/era_fight/what_if_others.rs:80` (`EAGLE_KIT`), `crates/sf-engine/src/era.rs:465`
- [ ] Eagle what-if SF2 ST (Standard and Old loadouts): the same six specials and two command normals; Standard adds super MANCHESTER GOLD (QCF2+P), Old has no super — `crates/sf-engine/src/era_fight/what_if.rs:275` (`what_if_finisher`)
- [ ] Eagle SFZ3 A-ISM (canon), specials: MANCHESTER BLACK (QCB+P), CANTERBURY BLUE (QCF+P), OXFORD RED (HCF+K), LIVERPOOL WHITE (QCB+K, overhead), ST ANDREWS GREEN (DP+P) — `crates/sf-engine/src/era_fight/alpha_moves.rs:264` (`EAGLE`)
- [ ] Eagle SFZ3 A-ISM, supers and system: MANCHESTER GOLD (QCB2+P), UNION JACK PLATINUM (QCF2+P), ALPHA COUNTER (P), ALPHA COUNTER (K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:264`, `crates/sf-engine/src/moves.rs:1608`
- [ ] Eagle SFZ3 V-ISM: the same five specials, CUSTOM COMBO, ALPHA COUNTER (P)/(K); no supers — `crates/sf-engine/src/moves.rs:1588`, `crates/sf-engine/src/era_fight.rs:872`
- [ ] Eagle SFZ3 X-ISM: MANCHESTER BLACK, OXFORD RED, LIVERPOOL WHITE, super MANCHESTER GOLD only; no CANTERBURY BLUE, ST ANDREWS GREEN, alpha counter — `crates/sf-engine/src/era_fight/alpha_moves.rs:264`
- [ ] Eagle has no SFZ1, SFZ2 or SFZ2A style — `crates/sf-engine/src/era.rs:583` (`revisions`)
- [ ] Eagle what-if SF3 3S (Super Art I/II/III): the six kit specials, EX versions of MANCHESTER BLACK, CANTERBURY BLUE, OXFORD RED and ST ANDREWS GREEN, TWO STICK THRUST, DIVE THRUST, PARRY, UNIVERSAL OVERHEAD; one super by Art: MANCHESTER GOLD / UNION JACK / ALBION TEMPEST — `crates/sf-engine/src/era_fight/what_if_others.rs:80`, `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Eagle has no SF3 NG or 2I style — `crates/sf-engine/src/era.rs:465`
- [ ] Eagle what-if USF4 (Ultra I / II / Double): kit specials and EX versions, command normals, FOCUS ATTACK, RED FOCUS ATTACK; super MANCHESTER GOLD, Ultras UNION JACK (I) and ALBION TEMPEST (II) — `crates/sf-engine/src/era_fight/what_if_others.rs:80`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Eagle has no SF4, SSF4 or AE2012 style — `crates/sf-engine/src/era.rs:465`
- [ ] Eagle what-if SF5 CE (four V-Skill/V-Trigger loadouts): kit specials and EX versions, command normals, Critical Art MANCHESTER GOLD, V-Skill CANTERBURY BLUE or ST ANDREWS GREEN, V-Trigger UNION JACK or ALBION TEMPEST, V-REVERSAL, V-SHIFT, V-SHIFT BREAK — `crates/sf-engine/src/era_fight/what_if_others.rs:80`, `crates/sf-engine/src/era_fight/sf5.rs:682` (`sf5_active_moves`)
- [ ] Eagle has no SF5 or SF5 AE style — `crates/sf-engine/src/era.rs:465`
- [ ] Eagle what-if SF6: kit specials, OD versions of MANCHESTER BLACK, CANTERBURY BLUE, OXFORD RED and ST ANDREWS GREEN, command normals, supers MANCHESTER GOLD, UNION JACK, ALBION TEMPEST, DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL — `crates/sf-engine/src/era_fight/what_if_others.rs:80`, `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Eagle has no SF KESSEN style — `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)
- ~~Eagle costumes: 1987 only, plus Alpha in SFZ — `crates/sf-engine/src/era.rs:657` (`costumes`)~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- [ ] Eagle as CPU in the 1987 game: his ROM attacks (hit functions 0x47914 to 0x47ba8) — `crates/sf-engine/src/fighter.rs:350`

#### Adon

- [ ] Adon, tournament fighter, ROM move table 0x17f7c — `crates/sf-engine/src/roster.rs:133` (`TournamentFighter::Adon`)
- [ ] Adon 1987 style, specials: RISING JAGUAR (DP+P), JAGUAR KICK (QCB+K); no throw — `crates/sf-engine/src/moves.rs:1367` (`REGISTRY`), `crates/sf-engine/src/moves.rs:1379`
- [ ] Adon 1987 standing normals: LP double jab, MP and HP body punch, LK and MK low kick, HK knee-and-roundhouse — `crates/sf-engine/src/data_bank.rs:6284` (`mod adon`)
- [ ] Adon 1987 crouching normals: punch (all strengths), LK/MK crouching kick, HK sweep; crouch, standing and crouching block — `crates/sf-engine/src/data_bank.rs:6275` (`mod adon` doc and `build`)
- [ ] Adon 1987 jumping normals: jump punches (neutral, downward forward/back), neutral kicks (light/medium and high heavy), forward/back kicks are his flying kick (dive and somersault) — `crates/sf-engine/src/data_bank.rs:6606`
- [ ] Adon SF1+ style: RISING JAGUAR, JAGUAR KICK (same list as 1987, no command normals) — `crates/sf-engine/src/moves.rs:1367`
- [ ] Adon throw: the clinch knee (grabs the head, knees, shoves away) — `art/recipes/adon.json:199` (`"throw"`)
- [ ] Adon what-if SF2 HF: RISING JAGUAR (DP+K), JAGUAR KICK (RDP+K), JAGUAR TOOTH (HCB+K), AIR JAGUAR KICK (jump, K); no super — `crates/sf-engine/src/era_fight/what_if_others.rs:95` (`ADON_KIT`)
- [ ] Adon what-if SF2 ST (Standard and Old): the same four specials; Standard adds super JAGUAR VARIED ASSAULT (QCF2+P), Old has none — `crates/sf-engine/src/era_fight/what_if_others.rs:95`, `crates/sf-engine/src/era_fight/what_if.rs:275`
- [ ] Adon has no SF2 WW, CE or Super style — `crates/sf-engine/src/era.rs:465`
- [ ] Adon SFZ1 (canon): RISING JAGUAR (DP+K, also QCF then up-forward, unlisted), JAGUAR KICK (RDP+K), JAGUAR TOOTH (HCB+K), supers JAGUAR VARIED ASSAULT (short QCF2+P) and JAGUAR REVOLVER (QCB2+K), ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:224` (`ADON`)
- [ ] Adon SFZ2 (canon): RISING JAGUAR, JAGUAR KICK, JAGUAR TOOTH, JAGUAR VARIED ASSAULT, JAGUAR REVOLVER, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:224`
- [ ] Adon SFZ2A (canon): RISING JAGUAR, JAGUAR KICK, JAGUAR TOOTH, JAGUAR VARIED ASSAULT, JAGUAR REVOLVER, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:224`
- [ ] Adon SFZ3 A-ISM: RISING JAGUAR, JAGUAR KICK, JAGUAR TOOTH, JAGUAR VARIED ASSAULT, JAGUAR REVOLVER, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:224`
- [ ] Adon SFZ3 V-ISM: RISING JAGUAR, JAGUAR KICK, JAGUAR TOOTH, CUSTOM COMBO, ALPHA COUNTER (P)/(K); no supers — `crates/sf-engine/src/era_fight/alpha_moves.rs:224`, `crates/sf-engine/src/moves.rs:1588`
- [ ] Adon SFZ3 X-ISM: RISING JAGUAR, JAGUAR TOOTH, AIR JAGUAR KICK (jump, K), super JAGUAR VARIED ASSAULT; no JAGUAR KICK — `crates/sf-engine/src/era_fight/alpha_moves.rs:224`
- [ ] Adon what-if SF3 3S (Art I/II/III): the four kit specials, EX RISING JAGUAR, EX JAGUAR KICK, EX JAGUAR TOOTH, PARRY, UNIVERSAL OVERHEAD; one super by Art: JAGUAR VARIED ASSAULT / JAGUAR REVOLVER / JAGUAR AVALANCHE — `crates/sf-engine/src/era_fight/what_if_others.rs:95`, `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Adon SSF4 (Ultra I / II), specials: RISING JAGUAR, JAGUAR TOOTH, JAGUAR KICK (QCB+K), AIR JAGUAR KICK (jump QCB+K), and EX of each — `crates/sf-engine/src/era_fight/sf4.rs:316` (`ADON`)
- [ ] Adon SSF4, supers and system: super JAGUAR VARIED ASSAULT (QCF2+P), Ultra I JAGUAR REVOLVER (QCB2+KKK), Ultra II JAGUAR AVALANCHE (QCF2+KKK), FOCUS ATTACK — `crates/sf-engine/src/era_fight/sf4.rs:316`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Adon AE2012 (Ultra I / II): the SSF4 move list (four specials with EX, super, two Ultras, FOCUS ATTACK) — `crates/sf-engine/src/era_fight/sf4.rs:316`
- [ ] Adon USF4 (Ultra I / II / Double): the SSF4 move list plus RED FOCUS ATTACK — `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Adon has no SF4 (vanilla) style — `crates/sf-engine/src/era.rs:605` (`revisions`)
- [ ] Adon what-if SF5 CE (four loadouts): kit specials, EX RISING JAGUAR, EX JAGUAR KICK, EX JAGUAR TOOTH, Critical Art JAGUAR VARIED ASSAULT, V-Skill RISING JAGUAR or JAGUAR TOOTH, V-Trigger JAGUAR REVOLVER or JAGUAR AVALANCHE, V-REVERSAL, V-SHIFT, V-SHIFT BREAK — `crates/sf-engine/src/era_fight/what_if_others.rs:95`, `crates/sf-engine/src/era_fight/sf5.rs:682`
- [ ] Adon has no SF5 or SF5 AE style — `crates/sf-engine/src/era.rs:465`
- [ ] Adon what-if SF6: kit specials, OD RISING JAGUAR, OD JAGUAR KICK, OD JAGUAR TOOTH, supers JAGUAR VARIED ASSAULT, JAGUAR REVOLVER, JAGUAR AVALANCHE, DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL — `crates/sf-engine/src/era_fight/what_if_others.rs:95`, `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Adon has no SF KESSEN style — `crates/sf-engine/src/era.rs:429`
- ~~Adon costumes: 1987 only, plus Alpha in SFZ — `crates/sf-engine/src/era.rs:657`~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- [ ] Adon as CPU in the 1987 game: his ROM attacks (hit functions 0x47c16 to 0x47e3c) — `crates/sf-engine/src/fighter.rs:359`

#### Sagat

- [ ] Sagat, tournament fighter, ROM move table 0x181ec — `crates/sf-engine/src/roster.rs:134` (`TournamentFighter::Sagat`)
- [ ] Sagat 1987 style, specials: HIGH TIGER SHOT (QCF+P), LOW TIGER SHOT (QCF+K), TIGER KNEE (DP+K); no throw — `crates/sf-engine/src/moves.rs:1396` (`REGISTRY`), `crates/sf-engine/src/moves.rs:1408`, `crates/sf-engine/src/moves.rs:1420`
- [ ] Sagat 1987 standing normals: LP jab, MP and HP step punch, LK low kick, MK and HK high kick — `crates/sf-engine/src/data_bank.rs:6796` (`mod sagat`)
- [ ] Sagat 1987 crouching normals: punch (all strengths), LK/MK crouching kick, HK three-part sweep; crouch, standing and crouching block — `crates/sf-engine/src/data_bank.rs:6784` (`mod sagat` doc and `build`)
- [ ] Sagat 1987 jumping normals: jump punches (neutral, downward forward/back), neutral kicks (light/medium and high heavy), forward/back downward kick — `crates/sf-engine/src/data_bank.rs:7180`
- [ ] Sagat SF1+ style: HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE (same list as 1987) — `crates/sf-engine/src/moves.rs:1396`
- [ ] Sagat throw: the tiger clinch (seizes the head, knees, throws down) — `art/recipes/sagat.json:216` (`"throw"`)
- [ ] Sagat SF2 WW (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE (QCF then up-forward +K), TIGER UPPERCUT (DP+P) — `crates/sf-engine/src/moves.rs:1667`
- [ ] Sagat SF2 CE (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE, TIGER UPPERCUT — `crates/sf-engine/src/moves.rs:1667`
- [ ] Sagat SF2 HF (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE, TIGER UPPERCUT — `crates/sf-engine/src/moves.rs:1667`
- [ ] Sagat SF2 Super (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE, TIGER UPPERCUT — `crates/sf-engine/src/moves.rs:1667`
- [ ] Sagat SF2 ST, Standard (New Sagat): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE (down, forward, up-forward +K), TIGER UPPERCUT, super TIGER GENOCIDE (QCF2+P, or short QCF2 ending with K) — `crates/sf-engine/src/moves.rs:1682`
- [ ] Sagat SF2 ST, Old (O.Sagat): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE, TIGER UPPERCUT; no super — `crates/sf-engine/src/moves.rs:1682`, `crates/sf-engine/src/era.rs:634`
- [ ] Sagat Super Turbo normals set: separate close and far standing normals, crouching normals and jump normals for New and Old — `crates/sf-engine/src/data_bank.rs:111` (`st_sagat_melee`, `st_sagat_air`, `st_sagat_normals`, `st_sagat_standing`)
- [ ] Sagat SFZ1 (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER BLOW (DP+P), TIGER CRUSH (DP+K), supers TIGER GENOCIDE (short QCF2+K), TIGER CANNON (QCF2+P), TIGER RAID (QCB2+K), ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:186` (`SAGAT`)
- [ ] Sagat SFZ2 (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER BLOW, TIGER CRUSH, TIGER GENOCIDE, TIGER CANNON, TIGER RAID, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:186`
- [ ] Sagat SFZ2A (canon): HIGH TIGER SHOT, LOW TIGER SHOT, TIGER BLOW, TIGER CRUSH, TIGER GENOCIDE, TIGER CANNON, TIGER RAID, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:186`
- [ ] Sagat SFZ3 A-ISM: HIGH TIGER SHOT, LOW TIGER SHOT, TIGER BLOW, TIGER CRUSH, ANGRY CHARGE (QCF+PPP), TIGER GENOCIDE, TIGER CANNON, TIGER RAID, ALPHA COUNTER (P)/(K) — `crates/sf-engine/src/era_fight/alpha_moves.rs:186`
- [ ] Sagat SFZ3 V-ISM: HIGH TIGER SHOT, LOW TIGER SHOT, TIGER BLOW, TIGER CRUSH, CUSTOM COMBO, ALPHA COUNTER (P)/(K); no supers — `crates/sf-engine/src/era_fight/alpha_moves.rs:186`, `crates/sf-engine/src/moves.rs:1588`
- [ ] Sagat SFZ3 X-ISM: HIGH TIGER SHOT, LOW TIGER SHOT, TIGER UPPERCUT (DP+P), TIGER CRUSH (QCF then up-forward +K), super TIGER GENOCIDE only — `crates/sf-engine/src/era_fight/alpha_moves.rs:186`
- [ ] Sagat what-if SF3 3S (Art I/II/III): TIGER SHOT, GROUND TIGER SHOT, TIGER UPPERCUT, TIGER KNEE CRUSH and EX of each, PARRY, UNIVERSAL OVERHEAD; one super by Art: TIGER GENOCIDE / TIGER CANNON / TIGER RAID — `crates/sf-engine/src/era_fight/what_if_others.rs:122` (`SAGAT_KIT`), `crates/sf-engine/src/era_fight/sf3.rs:385`
- [ ] Sagat has no SF3 NG or 2I style — `crates/sf-engine/src/era.rs:465`
- [ ] Sagat SF4 (Ultra I only), specials: TIGER SHOT, LOW TIGER SHOT, TIGER UPPERCUT, TIGER KNEE CRUSH and EX of each — `crates/sf-engine/src/era_fight/sf4.rs:306` (`SAGAT`)
- [ ] Sagat SF4, supers and system: super TIGER GENOCIDE (QCF2+K), Ultra I TIGER DESTRUCTION (QCF2+KKK), FOCUS ATTACK — `crates/sf-engine/src/era_fight/sf4.rs:306`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Sagat SSF4 (Ultra I / II): the four specials with EX, TIGER GENOCIDE, TIGER DESTRUCTION, TIGER CANNON (Ultra II, QCF2+PPP), ANGRY SCAR (QCB2+K), FOCUS ATTACK — `crates/sf-engine/src/era_fight/sf4.rs:306`
- [ ] Sagat AE2012 (Ultra I / II): the SSF4 move list — `crates/sf-engine/src/era_fight/sf4.rs:306`
- [ ] Sagat USF4 (Ultra I / II / Double): the SSF4 move list plus RED FOCUS ATTACK — `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] Sagat SF5 AE (V-Skill I with V-Trigger I or II), specials: HIGH TIGER SHOT, LOW TIGER SHOT, TIGER KNEE, TIGER UPPERCUT, EX TIGER UPPERCUT, EX TIGER KNEE CRUSH, EX TIGER SHOT, EX GRAND TIGER SHOT, Critical Art TIGER RAMPAGE (QCF2+K) — `crates/sf-engine/src/era_fight/sf5.rs:376` (`SAGAT_EX`), `crates/sf-engine/src/era_fight/sf5.rs:412`
- [ ] Sagat SF5 AE, system: V-Skill ANGRY CHARGE, V-Reversal TIGER REVENGE; V-Trigger I TIGER CHARGE with follow-up TIGER CANNON; V-Trigger II TIGER ASSAULT with follow-ups TIGER SPIKE and TIGER RUSH (forward) — `crates/sf-engine/src/era_fight/sf5.rs:421`, `crates/sf-engine/src/era_fight/sf5.rs:446`, `crates/sf-engine/src/era_fight/sf5.rs:468`, `crates/sf-engine/src/era_fight/sf5.rs:500`
- [ ] Sagat SF5 CE (V-Skill I or II with V-Trigger I or II): the AE list plus V-Skill II HANUMAN CHARGE, V-SHIFT and V-Shift Break TIGER TORNADO — `crates/sf-engine/src/era_fight/sf5.rs:421`, `crates/sf-engine/src/era_fight/sf5.rs:510`, `crates/sf-engine/src/era_fight/sf5.rs:682`
- [ ] Sagat has no SF5 (vanilla) style — `crates/sf-engine/src/era.rs:614`
- [ ] Sagat what-if SF6, specials: TIGER SHOT, GROUND TIGER SHOT, TIGER UPPERCUT, TIGER KNEE CRUSH, TIGER NEXUS (QCB+K, with a follow-up after hit or guard), and OD of each — `crates/sf-engine/src/era_fight/what_if_others.rs:128` (`SAGAT_SF6`), `crates/sf-engine/src/data_bank.rs:294`
- [ ] Sagat what-if SF6, supers and system: TIGER CANNON (QCF2+P), SAVAGE TIGER (QCB2+K), TIGER VANQUISHER (QCF2+K), DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL — `crates/sf-engine/src/era_fight/what_if_others.rs:166` (`super_input`), `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] Sagat has no SF KESSEN style — `crates/sf-engine/src/era.rs:429`
- ~~Sagat costumes: 1987 only, plus SF2 in SF2 and Alpha in SFZ — `crates/sf-engine/src/era.rs:657`~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- [ ] Sagat as CPU in the 1987 game: his ROM attacks (hit functions 0x47eaa to 0x480d0) — `crates/sf-engine/src/fighter.rs:367`

#### Shared by Eagle, Adon, Sagat

- [ ] SF4-family dash and backdash (double tap; used in SF4 styles, canon and what-if) (?) — `crates/sf-engine/src/era_fight/sf4.rs:19` (`DASH`, `BACKDASH`), `crates/sf-engine/src/era_fight/sf4.rs:690`

#### Roster of 40 and release gate

- [ ] 40-slot roster: the 12 tournament fighters in slots 0-11, then 28 bonus challengers in slots 12-39 in wave order — `crates/sf-engine/src/roster.rs:467` (`RosterFighter::ALL`)
- [ ] Release gate: a challenger is offered only with `bonus_challengers` on and his wave within the released count, which is 0 at the freeze, so no challenger appears on any select screen — `crates/sf-video/src/background_bank.rs:176` (`RELEASED_WAVES = 0`), `crates/sf-engine/src/front/session.rs:961` (`released_bonus`)
- [ ] `bonus_challengers` setting key (on in Definitive Overhaul); its menu row BONUS CHALLENGERS is greyed out — `crates/sf-engine/src/config.rs:1210`, `crates/sf-engine/src/front/settings.rs:967`
- [ ] `secret_intrusions` setting key; its menu row SECRET RIVALS is greyed out, and no live fight reads it — `crates/sf-engine/src/config.rs:1214`, `crates/sf-engine/src/front/settings.rs:968`

#### Evil Ryu (wave 1; built, not offered on the select; reachable by the routes below)

- *(information, not held: ruling 1, Evil Ryu as a roster challenger is not offered at the freeze)* Evil Ryu, bonus challenger slot 12, wave 1, fights on a table copied from Ryu's with Satsui overrides — `crates/sf-engine/src/roster.rs:294`, `crates/sf-engine/src/roster.rs:552` (`fight_host`)
- [ ] Route: Arcade awakening. In the Thailand final round of Ryu vs Sagat (either side), Ryu turns into Evil Ryu, with the kit chosen by his style (needs full cast and era rules) — `crates/sf-engine/src/tasks.rs:6421` (`start_satsui_awakening`), `crates/sf-engine/src/config.rs:512` (`for_awakening`)
- *(information, not held: ruling 2, developer only)* Route (developer): launch flags `--evil-ryu-usf2`, `--evil-ryu-alpha2`, `--evil-ryu-alpha3-a`, `--evil-ryu-alpha3-v`, `--evil-ryu-alpha3-x`, `--evil-ryu-ae2012`, `--evil-ryu-ae2012-ultra2`, `--evil-ryu-usf4`, `--kage-sfv`, `--kage-sfv-ii`, `--evil-ryu-sf6`; each opens Evil Ryu vs Sagat at the Thailand final — `crates/sf-game/src/main.rs:182`, `crates/sf-engine/src/front/session.rs:1235`
- *(information, not held: ruling 1, Evil Ryu as a roster challenger is not offered at the freeze)* Evil Ryu SF1 kit (own table): HADOKEN (LP/MP), SHAKUNETSU HADOKEN (HP), METSU SHORYUKEN, TATSUMAKI, ASHURA SENKU FORWARD (DP+K), ASHURA SENKU BACKWARD (RDP+K) — `crates/sf-engine/src/moves/challengers.rs:98` (`EVIL_RYU_SPECIALS`)
- *(information, not held: ruling 1, Evil Ryu as a roster challenger is not offered at the freeze)* Evil Ryu SF1+ kit (own table): the six SF1 specials plus ZUGAIHASATSU (forward+MP) and SENPUKYAKU (forward+MK) — `crates/sf-engine/src/moves/challengers.rs:108` (`EVIL_RYU_COMMAND_NORMALS`)
- *(information, not held: ruling 1, Evil Ryu as a roster challenger is not offered at the freeze)* Evil Ryu normals: Ryu's 1987 normals copied to his table — `crates/sf-engine/src/roster.rs:546` (doc comment on `fight_host`)
- [ ] Evil Ryu USF2 profile (ST): HADOKEN, SHAKUNETSU HADOKEN, METSU SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, ASHURA SENKU FORWARD/BACKWARD (DP+K / RDP+K), RAGING DEMON (LP, LP, forward, LK, HP, full gauge) — `crates/sf-engine/src/front/moves.rs:203` (`with_evil_ryu_moves`)
- [ ] Evil Ryu Alpha 2 profile, specials and normals: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, COLLARBONE BREAKER, SENPUKYAKU, ASHURA SENKU FORWARD/BACKWARD (PPP/KKK), HADO NO KAMAE (FAKE) — `crates/sf-engine/src/era_fight.rs:118` (`EVIL_RYU_ALPHA_MOVES`), `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu Alpha 2 profile, supers, system and throw: SHINKUU HADOKEN, MESSATSU GOSHORYU, SHINKUU TATSUMAKI, RAGING DEMON (LV 3), ALPHA COUNTER (P)/(K), CUSTOM COMBO, TOMOE NAGE (MK/HK) — `crates/sf-engine/src/era_fight.rs:118`, `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu Alpha 3 A-ISM, specials and normals: HADOKEN, SHORYUKEN, TATSUMAKI, AIR TATSUMAKI, SHAKUNETSU HADOKEN, COLLARBONE BREAKER, SENPUKYAKU, ASHURA SENKU FORWARD/BACKWARD — `crates/sf-engine/src/era_fight.rs:118`
- [ ] Evil Ryu Alpha 3 A-ISM, supers, system and throws: SHINKUU HADOKEN, MESSATSU GOSHORYU, SHINKUU TATSUMAKI, RAGING DEMON (LV 3), ALPHA COUNTER (BLOCK), SHOULDER THROW, AIR SHOULDER THROW, TOMOE NAGE — `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu Alpha 3 V-ISM: the Alpha 3 specials and normals, ALPHA COUNTER SWEEP, VARIABLE COMBO (50%+), the three throws; no supers — `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu Alpha 3 X-ISM: the Alpha 3 specials and COLLARBONE BREAKER, RAGING DEMON (full gauge), the three throws; no other supers listed, no alpha counter — `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu AE2012 (Ultra I or II), specials: HADOKEN, SHORYUKEN, TATSUMAKI SENPUKYAKU, SHAKUNETSU HADOKEN, AIR TATSUMAKI, RYUSOKYAKU, ZUGAIHASATSU, EX of all but SHAKUNETSU and ZUGAIHASATSU, ASHURA SENKU FORWARD/BACKWARD — `crates/sf-engine/src/era_fight/sf4.rs:285` (`EVIL_RYU_SF4`)
- [ ] Evil Ryu AE2012, supers, system and throws: Ultra I METSU HADOKEN or Ultra II MESSATSU GOSHORYU, RAGING DEMON (full gauge), FOCUS ATTACK, FADC, SHOULDER THROW, TOMOE NAGE — `crates/sf-engine/src/era_fight/sf4.rs:285`, `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu USF4: the AE2012 specials with both Ultras (METSU HADOKEN, MESSATSU GOSHORYU), RAGING DEMON, FOCUS ATTACK, FADC, RED FOCUS (2 STOCKS), EX RED FOCUS (3 STOCKS), SHOULDER THROW, TOMOE NAGE — `crates/sf-engine/src/era_fight/sf4.rs:285`, `crates/sf-engine/src/front/moves.rs:203`
- *(information, not held: ruling 2, developer only)* Kage (developer, `--kage-sfv` / `--kage-sfv-ii`), specials and normals: SHORYUKEN, HADOKEN, SHAKUNETSU HADOKEN, KUREKIJIN, RYUSOKYAKU, EX SHORYUKEN, EX HADOKEN, EX KUREKIJIN, ZUGAIHASATSU, TENMAKUJINKYAKU, Critical Art METSU SHORYUKEN — `crates/sf-engine/src/era_fight/sf5.rs:350` (`KAGE_SPECIALS`), `crates/sf-engine/src/era_fight/sf5.rs:682`
- *(information, not held: ruling 2, developer only)* Kage V-Skill I / V-Trigger I: SENHA KASSATSU, TAIGYAKU MUDO, ASHURA SENKU FORWARD/BACKWARD, SENBUGEKI, V-SHIFT, YASHAZUKI — `crates/sf-engine/src/era_fight/sf5.rs:544`, `crates/sf-engine/src/era_fight/sf5.rs:552`, `crates/sf-engine/src/era_fight/sf5.rs:783`
- *(information, not held: ruling 2, developer only)* Kage V-Skill II / V-Trigger II: SEKIEIKEN, RIKUDO OSATSU, MISOGI, SHUN GOKU SATSU (VT II), SENBUGEKI, V-SHIFT, YASHAZUKI — `crates/sf-engine/src/era_fight/sf5.rs:544`, `crates/sf-engine/src/era_fight/sf5.rs:780`, `crates/sf-engine/src/front/moves.rs:203`
- [ ] Evil Ryu SF6 profile (awakening with Ryu on SF6, or a developer flag), specials: HADOKEN, SHORYUKEN, TATSUMAKI, SHAKUNETSU HADOKEN, ASHURA SENKU FORWARD/BACKWARD, RYUSOKYAKU, OD HADOKEN, OD SHORYUKEN, OD TATSUMAKI, OD SHAKUNETSU HADOKEN, OD RYUSOKYAKU — `crates/sf-engine/src/era_fight/sf6.rs:369` (`sf6_active_moves`)
- [ ] Evil Ryu SF6 profile, supers and system: SHINKU HADOKEN, SHIN HASHOGEKI, METSU SHORYUKEN, SHUN GOKU SATSU (CA), DRIVE IMPACT, DRIVE PARRY, DRIVE RUSH, DRIVE REVERSAL — `crates/sf-engine/src/era_fight/sf6.rs:219`, `crates/sf-engine/src/era_fight/sf6.rs:487`
- *(information, not held: ruling 1, Evil Ryu as a roster challenger is not offered at the freeze)* Evil Ryu has no SF2, SFZ, SF3, SF4, SF5, SF6 or KESSEN entry of his own as a roster challenger (his later eras are only the awakening/flag profiles above) — `crates/sf-engine/src/era.rs:544` (`bonus_families`)

#### M. Bison (wave 1; built, not reachable by a player at the freeze)

- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison, bonus challenger slot 13, wave 1 (defined, not released): own table from his own drawings, Sagat as fight host (walk-in, sounds, theme, Training CPU) — `crates/sf-engine/src/data_bank.rs:1305` (`build_bison_slot`), `crates/sf-engine/src/roster.rs:295`
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison SF1 specials (charge): PSYCHO CRUSHER (back-forward+P), DOUBLE KNEE PRESS (back-forward+K), HEAD PRESS (down-up+K), DEVIL REVERSE (down-up+P) (defined, not released) — `crates/sf-engine/src/moves/challengers.rs:141` (`BISON_SPECIALS`)
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison SF1+: the four charge specials plus PSYCHO SHOT (QCF+P), PSYCHO BLAST (QCF+K), PSYCHO INFERNO (QCB+P) (defined, not released) — `crates/sf-engine/src/moves/challengers.rs:151` (`BISON_EXTRAS`)
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison SF1+ Bison Warp: WARP BEHIND (DP+PPP), WARP IN FRONT (DP+KKK), WARP BACK (RDP+PPP), WARP TO THE WALL (RDP+KKK) (defined, not released) — `crates/sf-engine/src/moves/challengers.rs:151`
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison SF1+: command normal PSYCHO AXE (forward+HP) and follow-up SKULL DIVER (punch in the Head Press bounce) (defined, not released) — `crates/sf-engine/src/moves/challengers.rs:163`, `crates/sf-engine/src/moves/challengers.rs:184`
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison normals: standing jab, strong, fierce, short, forward, roundhouse; crouching jab, strong, fierce, short, and the slide; jumping jab, strong, punch, short, forward, heavy kick (defined, not released) — `crates/sf-engine/src/data_bank/bison.rs:522`, `crates/sf-engine/src/data_bank/bison.rs:1027`
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison throw (defined, not released) — `crates/sf-engine/src/data_bank.rs:1323` (`set_throw_entry`)
- *(information, not held: ruling 1, M. Bison has no player route at the freeze)* M. Bison has no other era style (defined, not released) — `crates/sf-engine/src/era.rs:544`

#### Unreleased bonus challengers (no kit; `bonus_families` is empty)

- *(information, not held: ruling 1, not released)* Gou (Gou Hibiki), wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:296`
- *(information, not held: ruling 1, not released)* Dan, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:297`
- *(information, not held: ruling 1, not released)* Gouken, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:298`
- *(information, not held: ruling 1, not released)* Akuma, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:299`
- *(information, not held: ruling 1, not released)* Goutetsu, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:300`
- *(information, not held: ruling 1, not released)* Chun-Li, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:301`
- *(information, not held: ruling 1, not released)* Guile, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:302`
- *(information, not held: ruling 1, not released)* Dhalsim, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:303`
- *(information, not held: ruling 1, not released)* Oro, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:304`
- *(information, not held: ruling 1, not released)* Dorai, wave 2 (defined, not released) — `crates/sf-engine/src/roster.rs:305`
- *(information, not held: ruling 1, not released)* Guy, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:306`
- *(information, not held: ruling 1, not released)* Cody, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:307`
- *(information, not held: ruling 1, not released)* Rolento, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:308`
- *(information, not held: ruling 1, not released)* Sodom, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:309`
- *(information, not held: ruling 1, not released)* Rose, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:310`
- *(information, not held: ruling 1, not released)* Nash, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:311`
- *(information, not held: ruling 1, not released)* Haggar, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:312`
- *(information, not held: ruling 1, not released)* Zangief, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:313`
- *(information, not held: ruling 1, not released)* Vega, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:314`
- *(information, not held: ruling 1, not released)* Balrog, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:315`
- *(information, not held: ruling 1, not released)* Zeku, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:316`
- *(information, not held: ruling 1, not released)* Belger, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:317`
- *(information, not held: ruling 1, not released)* Poison, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:318`
- *(information, not held: ruling 1, not released)* Hugo, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:319`
- *(information, not held: ruling 1, not released)* Abigail, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:320`
- *(information, not held: ruling 1, not released)* Damnd, wave 3 (defined, not released) — `crates/sf-engine/src/roster.rs:321`

#### Older 13-challenger modules (not wired into play)

- ~~(?) Older list of 13 challengers with special names, stages and costumes (includes Sheng Long, which is not among the 28); the game uses its names only to check jukebox settings — `crates/sf-engine/src/bonus.rs:15` (`Challenger`), `crates/sf-game/src/main.rs:519`~~ *(struck, ruling 1: not wired into play)*
- ~~(?) Older bonus arcade route with secret rival intrusions and endings; only tests use it — `crates/sf-engine/src/bonus_arcade.rs:29` (`BonusRun`)~~ *(struck, ruling 1: not wired into play)*

#### Questions raised here

- The task says wave 1 (Evil Ryu and M. Bison) is released. The code at the freeze has `RELEASED_WAVES = 0` (`crates/sf-video/src/background_bank.rs:176`), so neither is offered on a select screen. Should they count as content to hold the cut-over to, and as "released"? I listed both in full.
- Evil Ryu is reachable through the Arcade awakening and developer launch flags; M. Bison I found no player route to (netplay and replay code can encode a challenger, but I found no way for a player to choose one). Is that intended?
- The older `crates/sf-engine/src/bonus.rs` / `crates/sf-engine/src/bonus_arcade.rs` modules: do they belong in the inventory, or are they dead code to drop?
- The awakening and the Evil Ryu / Kage profiles are Ryu content as much as challenger content; the Ryu section may list them too (possible duplicates).
- The throw is not a row in the MOVES panel for Eagle, Adon or Sagat; I listed it from the throw code and the art recipes.
- Move lists were derived by reading the list-building code (`crates/sf-engine/src/moves.rs:1542` `tournament_move_list` and the era `*_active_moves` functions), not by running the game.

## Rules

Paths are relative to the repo root at the freeze.

### Ruleset presets (`preset` key)

- [ ] Definitive Overhaul (`definitive_overhaul`, the default): every core toggle on except chip death; all roster options on; era style select on; era-default gauges; no Modern damage penalty — `crates/sf-engine/src/config.rs:61` (`RulesetPreset::DefinitiveOverhaul`), `crates/sf-engine/src/config.rs:362` (`CoreToggles::for_preset`)
- [ ] Faithful 1987 (`faithful_1987`): every core toggle off; original roster and country flow; original 1987 CPU — `crates/sf-engine/src/config.rs:63` (`RulesetPreset::Faithful1987`)
- [ ] Classic Competitive (`classic_competitive`): control toggles on, with Balanced Roster, True Combos, Cancels and Throws off; full cast and four countries only; Modern-scheme shortcut damage penalty on — `crates/sf-engine/src/config.rs:68` (`RulesetPreset::ClassicCompetitive`), `crates/sf-engine/src/config.rs:795` (`modern_control_damage_penalty`)
- [ ] Old names `sf1_plus_plus_competitive` / "SF1++ Competitive" still load as Classic Competitive — `crates/sf-engine/src/config.rs:111` (`LEGACY_CLASSIC_COMPETITIVE_NAMES`)
- [ ] Pure Footsies (1987+) (`pure_footsies_1987_plus`): as Classic Competitive but with original strict command trackers, no Modern penalty, and No Gauges — `crates/sf-engine/src/config.rs:71` (`PureFootsies1987Plus`), `crates/sf-engine/src/era.rs:293` (`GaugeMode::for_preset`)
- [ ] Custom (`custom`): any mix of toggles; editing a setting away from its preset flips to Custom — `crates/sf-engine/src/config.rs:73` (`Custom`), `crates/sf-engine/src/config.rs:855` (`sync_preset`)
- [ ] Choosing a preset resets toggles, roster options, SF1+ rules, gauge mode, comeback scaling, raw Drive Rush and Modern penalty — `crates/sf-engine/src/config.rs:819` (`apply_preset`)

### Core toggles (`[toggles]`; Settings, GAMEPLAY tab)

Default is Definitive Overhaul's value.

- [ ] POSITIVE EDGE: attacks come out on button press, not release (`positive_edge_attacks`, default on) — `crates/sf-engine/src/config.rs:157`
- [ ] NEGATIVE EDGE SPECIALS: releasing a button can fire a special (`negative_edge_specials`, on) — `crates/sf-engine/src/config.rs:160`
- [ ] RECOVERY BUFFER: inputs pressed during recovery or stun are kept (`recovery_input_buffer`, on) — `crates/sf-engine/src/config.rs:164`
- [ ] RECOVERY WINDOW: buffer length in frames (`recovery_buffer_window`, 0..30, default 4) — `crates/sf-engine/src/config.rs:167`, `crates/sf-engine/src/front/settings.rs:821`
- [ ] LENIENT COMMANDS: wider special-move trackers, release grace and diagonal Shoryuken shortcuts (`lenient_command_trackers`, on) — `crates/sf-engine/src/config.rs:170`
- [ ] COMMAND WINDOW: motion window in frames (`command_tracker_window`, 1..60, default 28; 1987 is 18) — `crates/sf-engine/src/config.rs:173`, `crates/sf-engine/src/config.rs:42`
- [ ] RELEASE GRACE: frames after the last direction in which the button still counts (`command_release_grace`, 0..30, default 8; 1987 is 0) — `crates/sf-engine/src/config.rs:176`, `crates/sf-engine/src/config.rs:47`
- [ ] WALK CANCEL: walking can be interrupted at once, and the back-walk shift is suppressed (`interruptible_walk_cycle`, on) — `crates/sf-engine/src/config.rs:180`
- [ ] ANYTIME JUMP ATTACKS: jump attacks can be pressed any time in the jump, up to 4 frames before landing (`anytime_jump_attacks`, on) — `crates/sf-engine/src/config.rs:183`, `crates/sf-engine/src/fighter.rs:9660`
- [ ] FAST PRE-JUMP: pre-jump crouch 4 frames instead of 9 (`fast_prejump_crouch`, on) — `crates/sf-engine/src/config.rs:186`, `crates/sf-engine/src/fighter.rs:1020`
- [ ] HIGH LOW BLOCK: back / down-back guard, lows and jump attacks must be guarded correctly, same for P1 and P2 (`standard_high_low_block`, on) — `crates/sf-engine/src/config.rs:188`, `crates/sf-engine/src/fighter.rs:3430`
- [x] BALANCED ROSTER: roster tuning (damage, chip, frame data, blockable single-hit Shoryuken, symmetric shotos) (`balanced_roster`, on) — `crates/sf-engine/src/config.rs:196` *(lifted: each fighter's data and a rule, ADR-0061 and ADR-0062; the SF1+ style is seated with it, under Definitive Overhaul or Custom, since CT11, ADR-0065, and that style's 1987 special damage and corner push-out wait on what a seat changes in play; the switches are configuration since CT10d, ADR-0063)*
- [x] TRUE COMBOS: modern hitstun/blockstun combo rule (`true_combos`, on) — `crates/sf-engine/src/config.rs:201`
- [x] CANCELS: normals cancel into specials (`cancels`, on) — `crates/sf-engine/src/config.rs:206`
- [x] THROWS: modern throws and throw tech (`throws`, on) — `crates/sf-engine/src/config.rs:211`
- [x] CHIP DEATH: chip damage can KO (`chip_death`, default OFF); with Balanced Roster on and this off, chip cannot KO — `crates/sf-engine/src/config.rs:213`, `crates/sf-engine/src/fighter.rs:3886`
- [ ] NO FIREBALL SLOWDOWN: removes the 1987 slowdown on projectile hits, except on a KO (`disable_fireball_slowdown`, on) — `crates/sf-engine/src/config.rs:215`, `crates/sf-engine/src/fighter.rs:5421`
- [ ] REAL SECOND TIMER: a timer unit is 60 frames instead of 19, and a tied match goes to a sudden-death round (`real_second_timer_and_draws`, on) — `crates/sf-engine/src/config.rs:217`, `crates/sf-engine/src/tasks.rs:3515`, `crates/sf-engine/src/tasks.rs:6468`
- [ ] FAIR CPU: CPU reaction delay, Retsu kick block fix, Sagat/Adon AI scaling (`fair_cpu_and_sagat_scaling`, on) — `crates/sf-engine/src/config.rs:219`, `crates/sf-engine/src/fighter.rs:9804`, `crates/sf-engine/src/fighter.rs:11124`
- [ ] CPU REACTION: frames before the CPU may react to your input (`cpu_reaction_delay`, 0..30, default 8; 1987 is 0) — `crates/sf-engine/src/config.rs:222`, `crates/sf-engine/src/fighter.rs:2355`
- [ ] MODERN PENALTY: Modern-scheme shortcut specials deal 20% less damage (`modern_control_damage_penalty`; on only in Classic Competitive) — `crates/sf-engine/src/config.rs:599`, `crates/sf-engine/src/front/settings.rs:838`, `crates/sf-engine/src/control.rs:248`

### SF1+ rules (`[sf1plus]`)

- [ ] Original 1987 damage for the shoto specials and Tiger Shot (`classic_1987_special_damage`; on in Faithful only) — `crates/sf-engine/src/sf1plus.rs:9`, `crates/sf-engine/src/fighter.rs:11052`
- [ ] Attack inputs are kept during the Super freeze (`disable_freeze_input_lockout`; off in Faithful, on elsewhere) — `crates/sf-engine/src/sf1plus.rs:11`, `crates/sf-engine/src/era_fight.rs:2447`
- [ ] SF2-style throws cannot be teched (`untechable_sf2_throws`, default off) — `crates/sf-engine/src/sf1plus.rs:13`
- [ ] Corner throw loops allowed (`allow_corner_throw_loops`, default off: fighters are separated after a corner throw) — `crates/sf-engine/src/sf1plus.rs:15`

### Era-wide and other match keys (`[era]`, match config)

- [ ] Era style select (per-fighter game style) is available in Definitive Overhaul, or Custom with Balanced Roster — `crates/sf-engine/src/config.rs:777` (`era_select_enabled`)
- [ ] Gauge mode "Era Default" (`era_default`) — `crates/sf-engine/src/era.rs:278`
- [ ] Gauge mode "No Gauges" (`no_gauges`): removes meters, stocks and guard gauge — `crates/sf-engine/src/era.rs:279`, `crates/sf-engine/src/era_fight.rs:1092`
- [ ] Gauge mode "Unified Gauge" (`unified`): every style gets one 3-stock gauge — `crates/sf-engine/src/era.rs:280`, `crates/sf-engine/src/era_fight.rs:1088`
- [ ] Disable comeback scaling (`disable_comeback_scaling`, default off): flat Ultra damage, no SF6 Critical Art bonus, no SF5 comeback effects — `crates/sf-engine/src/config.rs:605`, `crates/sf-engine/src/era_fight/sf6.rs:236`
- [ ] Disable raw Drive Rush (`disable_raw_drive_rush`, default off) — `crates/sf-engine/src/config.rs:607`, `crates/sf-engine/src/era_fight/sf6.rs:641`
- [ ] Legacy `[tour]` keys `rpg`, `projectile_only`, `no_blocking`, `survival_waves`, `time_attack_frames`, `dramatic`, `cross_era` (saved and sent over netplay; no rule reads them) (?) — `crates/sf-engine/src/config.rs:641` (`TourRules`)

### Roster rules (`[roster]`; Settings, ROSTER tab)

- [ ] FULL CAST (`full_cast`; off only in Faithful) — `crates/sf-engine/src/roster.rs:738`
- [ ] FOUR COUNTRIES start: Japan, USA, China, England (`four_country`; off only in Faithful) — `crates/sf-engine/src/roster.rs:740`
- [ ] WHAT IF STYLES (`what_if_styles`; on in Definitive) — `crates/sf-engine/src/roster.rs:742`
- [ ] Bonus challengers (`bonus_challengers`; on in Definitive; menu row greyed out) — `crates/sf-engine/src/roster.rs:744`, `crates/sf-engine/src/front/settings.rs:967`
- [ ] Secret rival intrusions (`secret_intrusions`; on in Definitive; menu row greyed out) — `crates/sf-engine/src/roster.rs:746`, `crates/sf-engine/src/front/settings.rs:968`
- [ ] BAN LIST: Unrestricted (default in every preset) — `crates/sf-engine/src/roster.rs:700` (`BanFormat::Unrestricted`)
- [ ] BAN LIST: Standard Tournament: Sagat banned; P1 Ryu banned while Balanced Roster is off — `crates/sf-engine/src/roster.rs:702` (`standard_tournament`)
- [ ] BAN LIST: Low-Tier / No-Shoto: Ryu and Ken banned — `crates/sf-engine/src/roster.rs:701` (`low_tier_no_shoto`)

### Rounds, timer, damage, difficulty

- [ ] DIFFICULTY 1..4 (`difficulty`, default 2) — `crates/sf-engine/src/front/settings.rs:1402`, `crates/sf-engine/src/config.rs:803`
- [ ] ROUND TIME 100 / 150 / 200 / 250 (`round_time`, default 100) — `crates/sf-engine/src/front/settings.rs:1404`, `crates/sf-engine/src/config.rs:804`
- [ ] Match is won at 2 round wins — `crates/sf-engine/src/tasks.rs:4142` (`wins_needed`)
- [ ] After three rounds the fighter with more wins takes the match; equal wins give no winner / CPU win unless sudden death applies — `crates/sf-engine/src/tasks.rs:6464` (`three_rounds`)
- [x] Time over: the higher health wins the round — `crates/sf-engine/src/tasks.rs:6324` (`time_over_judge`) *(lifted: weighed in sub-HP while both are seated, ADR-0065)*
- [x] Health is 48 points, split into 960 sub-points for finer damage in the overhaul — `crates/sf-engine/src/era_fight.rs:16` (`FULL_SUB_HP`) *(lifted: a seated fighter's, twenty to a point but for the sub-point a guarded special kept from a knock-out leaves, ADR-0065; damage finer than a point, the later styles' and, on the first game's styles, the Modern scheme's penalty, Training's floor and Evil Ryu's tenth in the 1987 style, comes with sub-HP kept as state)*
- [ ] Evil Ryu in SF1 style takes 1.10x damage — `crates/sf-engine/src/era_fight.rs:2478` (`glass_cannon`)
- [ ] Super freeze: 28 frames (18 for the Super Turbo supers) — `crates/sf-engine/src/era_fight.rs:18`, `crates/sf-engine/src/era_fight.rs:19`
- [ ] Arcade "Satsui awakening": Ryu vs Sagat at one win each going into the deciding round turns Ryu into an Evil Ryu form — `crates/sf-engine/src/tasks.rs:6421` (`start_satsui_awakening`)

### Combo rules (True Combos)

- [x] Ground hit reactions are hittable and can be comboed; no new juggles from this rule — `crates/sf-engine/src/combo/mod.rs:1`
- [x] Hitstun and blockstun come from per-move data, by fighter, with class medians as fallback — `crates/sf-engine/src/combo/mod.rs:274` (`class_default`)
- [x] Blockstun on a player's guard; during it you may switch high/low only — `crates/sf-engine/src/combo/mod.rs:1` (module rules)
- [x] One hit per move once it connects — `crates/sf-engine/src/combo/mod.rs:1` (module rules)
- [x] Combo damage scaling 100, 100, 80, 70, 60, 50, 40, 30, 20, 10 percent (minimum 1 damage) — `crates/sf-engine/src/combo/mod.rs:824` (`scale_percent`)
- [x] Projectile stun: 26 frames on hit — `crates/sf-engine/src/combo/mod.rs:286` (`PROJECTILE`)
- [ ] Per-style juggle limits for air hits — `crates/sf-engine/src/fighter.rs:3902` (`era_can_juggle`)
- [ ] Era styles other than SF1 and SF1+ always have cancels, throws and true combos whatever the toggles say; SF1 style never does — `crates/sf-engine/src/era_fight.rs:1878` (`era_offense_flag`)
- [x] Input buffering: the recovery buffer also records specials pressed during lock — `crates/sf-engine/src/fighter.rs:9225` (`record_recovery_buffer_frame`)
- [ ] Era styles give a motion 32 frames from its first direction or full charge — `crates/sf-engine/src/era_fight.rs:28` (`MOTION_WINDOW`)

### Cancel rules

- [x] Cancel window is 12 frames and opens only on contact (hit or guard), never on whiff — `crates/sf-engine/src/combo/cancel.rs:81` (`WINDOW`)
- [x] Only specials cancel a normal; there are no normal-into-normal chains here — `crates/sf-engine/src/combo/cancel.rs:1`
- [x] Cancelable: light punches, standing light kick, standing medium punch, crouching medium punch, crouching light/medium kick; heavies, sweep, standing medium kick, jump attacks and specials do not cancel (one table for every fighter) — `crates/sf-engine/src/combo/cancel.rs:154` (`window`)
- [x] A special buffered before the window opens comes out when it opens — `crates/sf-engine/src/fighter.rs:10386` (`cancel_from_buffer`)
- [ ] Super Turbo Ryu/Ken crouching normals have their own measured cancel windows — `crates/sf-engine/src/fighter/st_ryu_contact.rs:399` (`st_ryu_crouching_cancel_window`)
- [ ] Super Turbo grounded normal-into-Super cancels (Ryu, Ken crouching kicks, Sagat crouching normals) — `crates/sf-engine/src/fighter/st_ryu_shinku.rs:52` (`try_st_grounded_super_cancel`)
- [ ] Modern scheme: the assist button gives a 3-step auto combo by strength (36-frame window) — `crates/sf-engine/src/control.rs:183`

### Throw rules

- [ ] Throw by Forward or Back + heavy punch or heavy kick; no throws in SF1 style — `crates/sf-engine/src/fighter.rs:10477` (`try_throw`)
- [ ] Throw range 48; grabbed gap 32 — `crates/sf-engine/src/combo/throw.rs:56` (`RANGE`), `crates/sf-engine/src/combo/throw.rs:59`
- [ ] Throw damage 6 of 48 — `crates/sf-engine/src/combo/throw.rs:93` (`DAMAGE`)
- [ ] Throw tech window 7 frames — `crates/sf-engine/src/combo/throw.rs:84` (`TECH_WINDOW`)
- [ ] Teched throw pushes the fighters apart 28 — `crates/sf-engine/src/combo/throw.rs:88` (`TECH_PUSH`)
- [ ] Tech input: Forward/Back + heavy, or LP+LK in era styles; Modern macro button also techs — `crates/sf-engine/src/fighter.rs:10759` (`try_throw_tech`)
- [ ] A throw is untechable against an SF1-style victim, or an SF2 throw with the untechable rule on — `crates/sf-engine/src/fighter.rs:10674` (`start_throw`)
- [ ] Throw protection: 13 frames of wake-up invulnerability — `crates/sf-engine/src/combo/throw.rs:98` (`WAKEUP_INVULN`)
- [ ] Throw protection: no throwing an opponent who is airborne, in hitstun, blockstun, a throw, getting up or invulnerable — `crates/sf-engine/src/fighter.rs:10635` (`throw_target_is_vulnerable`)
- [ ] SF5 V-Shift is throw invulnerable — `crates/sf-engine/src/fighter.rs:10612` (`can_throw_at_range`), `crates/sf-engine/src/era_fight/sf5.rs:1216` (`sf5_throw_invulnerable`)
- [ ] Which fighters carry the victim across to the other side (Ryu, Ken, Geki, Joe, Lee, Eagle; others only on a back throw) — `crates/sf-engine/src/combo/throw.rs:72` (`crosses_original_side`)
- [ ] Super Turbo throws with softening and knee-bash mash/grip — `crates/sf-engine/src/combo/throw.rs:158` (`StRyuThrowFamily`), `crates/sf-engine/src/combo/throw.rs:195` (`can_soften`)

### Era-style system rules

- [ ] Style families: SF1, SF1+, SF2, SFZ, SF3, SF4, SF5, SF6, SF KESSEN — `crates/sf-engine/src/era.rs:12` (`EraFamily`)
- [ ] SF2: Super Turbo "Standard" (with Super) or "Old" loadout — `crates/sf-engine/src/era.rs:636` (`loadouts`)
- [ ] SFZ3 A-ISM / V-ISM / X-ISM: super gauge 3, 2 and 1 stocks — `crates/sf-engine/src/era_fight.rs:1079`
- [ ] Alpha air blocking (SFZ1/2/2A, SFZ3 A-ISM and V-ISM; off with No Gauges) — `crates/sf-engine/src/fighter.rs:9750` (`alpha_air_blocks`)
- [ ] Alpha Counter during blockstun, costs 1 stock; not in X-ISM — `crates/sf-engine/src/fighter.rs:7854` (`try_alpha_counter`), `crates/sf-engine/src/era_fight.rs:1111`
- [ ] Alpha Custom Combo, punch + kick of one strength (Evil Ryu Alpha 2: three buttons) — `crates/sf-engine/src/fighter.rs:7710` (`try_custom_combo`)
- [ ] SFZ3 guard power gauge and guard crush (60, X-ISM 72; 32-frame crush; capacity loss and recovery) — `crates/sf-engine/src/era_fight.rs:23`, `crates/sf-engine/src/era_fight.rs:25`
- [ ] SF3 parry: 6-frame window (projectiles 3), input Forward — `crates/sf-engine/src/era_fight/sf3.rs:21`, `crates/sf-engine/src/era_fight/sf3.rs:124`
- [ ] SF3 red parry: tighter 3-frame window (projectiles 2) — `crates/sf-engine/src/era_fight/sf3.rs:23`
- [ ] SF3 air parry — `crates/sf-engine/src/era_fight/sf3.rs:566` (`parry_airborne`)
- [ ] SF3 universal overhead (medium pair) — `crates/sf-engine/src/era_fight/sf3.rs:118`
- [ ] SF3 EX moves (2nd Impact and 3rd Strike) — `crates/sf-engine/src/era_fight/sf3.rs:25` (`EX_COST`)
- [ ] SF3 Super Art choice I / II / III — `crates/sf-engine/src/era.rs:638`, `crates/sf-engine/src/era_fight/sf3.rs:44`
- [ ] SF3 EX Joudan wall bounce — `crates/sf-engine/src/era_fight/sf3.rs:507` (`sf3_wall_bounce`)
- [ ] SF4 Focus Attack, levels 1 to 3, with armor and crumple — `crates/sf-engine/src/era_fight/sf4.rs:28`, `crates/sf-engine/src/era_fight/sf4.rs:392`
- [ ] SF4 Focus dash cancel / FADC (2 stocks) — `crates/sf-engine/src/era_fight/sf4.rs:460`
- [ ] USF4 Red Focus — `crates/sf-engine/src/era_fight/sf4.rs:664`
- [ ] SF4 EX moves and Super (4-stock gauge) — `crates/sf-engine/src/era_fight.rs:1086`
- [ ] SF4 revenge gauge and Ultra, damage 90-130% by revenge — `crates/sf-engine/src/era_fight/sf4.rs:22`, `crates/sf-engine/src/era_fight/sf4.rs:521`
- [ ] USF4 Ultra Double: both Ultras at 75% damage — `crates/sf-engine/src/era_fight/sf4.rs:532`
- [ ] USF4 delayed wake-up — `crates/sf-engine/src/era_fight/sf4.rs:939` (`era_sf4_wakeup_extra`)
- [ ] SF4 dash and backdash — `crates/sf-engine/src/era_fight/sf4.rs:682` (`era_sf4_dash`)
- [ ] SF4 mash specials (4 punch taps) — `crates/sf-engine/src/era_fight/sf4.rs:797`
- [ ] SF5 V-Skill (medium punch + medium kick) — `crates/sf-engine/src/era_fight/sf5.rs:421`
- [ ] SF5 V-Trigger (heavy punch + heavy kick), with follow-ups — `crates/sf-engine/src/era_fight/sf5.rs:446`, `crates/sf-engine/src/era_fight/sf5.rs:933`
- [ ] SF5 V-Reversal in blockstun — `crates/sf-engine/src/era_fight/sf5.rs:1094`
- [ ] SF5 CE V-Shift and Shift Break — `crates/sf-engine/src/era_fight/sf5.rs:1098`, `crates/sf-engine/src/era_fight/sf5.rs:46`
- [ ] SF5 EX moves (1 stock) and Critical Art (3 stocks) — `crates/sf-engine/src/era_fight/sf5.rs:1092`
- [ ] SF5 special cancel into V-Trigger / Critical Art — `crates/sf-engine/src/era_fight/sf5.rs:669` (`sf5_special_cancel`)
- [ ] SF5 crush counter — `crates/sf-engine/src/era_fight/sf5.rs:1282`
- [ ] SF5 white (recoverable) life — `crates/sf-engine/src/era_fight/sf5.rs:49`, `crates/sf-engine/src/era_fight/sf5.rs:221`
- [ ] SF6 system moves exist only for Ryu, Ken and Retsu — `crates/sf-engine/src/era_fight/sf6.rs:145` (`available`)
- [ ] SF6 Drive gauge, 6 stocks — `crates/sf-engine/src/era_fight/sf6.rs:35` (`FULL_DRIVE`)
- [ ] SF6 Drive Impact (heavy pair), armor, wall splat — `crates/sf-engine/src/era_fight/sf6.rs:487`
- [ ] SF6 Drive Parry and Perfect Parry — `crates/sf-engine/src/era_fight/sf6.rs:488`, `crates/sf-engine/src/era_fight/sf6.rs:879`
- [ ] SF6 Drive Rush: 1 stock raw, 3 stocks from a cancel — `crates/sf-engine/src/era_fight/sf6.rs:645`
- [ ] SF6 Drive Reversal (2 stocks) — `crates/sf-engine/src/era_fight/sf6.rs:662`
- [ ] SF6 Overdrive (OD) moves — `crates/sf-engine/src/era_fight/sf6.rs:857`
- [ ] SF6 Super Arts levels 1 to 3 and Critical Art at low health — `crates/sf-engine/src/era_fight/sf6.rs:236`, `crates/sf-engine/src/era_fight/sf6.rs:756`
- [ ] SF6 Burnout — `crates/sf-engine/src/era_fight/sf6.rs:522`
- [ ] SF6 Punish Counter — `crates/sf-engine/src/era_fight/sf6.rs:1016` (`sf6_is_punish`)
- [ ] SF6 recoverable health — `crates/sf-engine/src/era_fight/sf6.rs:950`
- [ ] SF KESSEN loadouts Balanced / Versatile / Super (super stocks 2/1/3 and Versatile stocks by round) — `crates/sf-engine/src/era.rs:187`
- [ ] SF KESSEN stun and dizzy (limits 30/34/35, 150-frame dizzy) — `crates/sf-engine/src/era_fight/stun.rs:12`, `crates/sf-engine/src/era_fight/stun.rs:14`
- [ ] SF KESSEN kit is built for Ryu only — `crates/sf-engine/src/era.rs:429` (`kessen_kit_built`)

### Control schemes (rule-affecting)

- [ ] CLASSIC scheme (default) — `crates/sf-engine/src/session_io.rs:14`
- [ ] PNEUMATIC scheme: strength by how long the button is pressed — `crates/sf-engine/src/session_io.rs:15`
- [ ] MODERN scheme: one special button plus direction, assist, and throw/pair macro button — `crates/sf-engine/src/session_io.rs:16`, `crates/sf-engine/src/control.rs:129`

### Mode-specific rules

- [ ] Dramatic Battle: LIFEBAR Shared (default) or Independent — `crates/sf-engine/src/dramatic.rs:17` (`LifebarMode`)
- [ ] Dramatic Battle: FRIENDLY FIRE on/off (default off) — `crates/sf-engine/src/dramatic.rs:34`
- [ ] Dramatic Battle: allies 960 and boss 1536 health; boss deals +25% — `crates/sf-engine/src/dramatic.rs:23`, `crates/sf-engine/src/fighter.rs:3959`
- [ ] World Tour mission: Rival Bout, best of three — `crates/sf-engine/src/world_tour/native.rs:16`
- [ ] World Tour mission: Survival Gauntlet, one round per wave with health recovery — `crates/sf-engine/src/world_tour/native.rs:18`, `crates/sf-engine/src/config.rs:705` (`single_round`)
- [ ] World Tour mission: Time Attack with a short clock — `crates/sf-engine/src/world_tour/native.rs:20`, `crates/sf-engine/src/config.rs:696` (`time_limit`)
- [ ] World Tour trial: No Blocking for P1 — `crates/sf-engine/src/world_tour/native.rs:40`
- [ ] World Tour trial: Projectile Defense, survive 60 ticks — `crates/sf-engine/src/world_tour/native.rs:41`
- [ ] World Tour trial: Combo Only (first hit and chip do nothing, later hits 125%) — `crates/sf-engine/src/world_tour/native.rs:42`, `crates/sf-engine/src/era_fight/world_tour.rs:138`
- [ ] World Tour trial: Pure Footsies, normals and throws only — `crates/sf-engine/src/world_tour/native.rs:43`
- [ ] World Tour mission: Era Style Mastery — `crates/sf-engine/src/world_tour/native.rs:194`
- [ ] World Tour mission: Dramatic Boss — `crates/sf-engine/src/world_tour/native.rs:207`
- [ ] World Tour RPG BOOSTS on/off — `crates/sf-engine/src/front/world_tour.rs:433`
- [ ] World Tour ATTACK 0..5 (+4% damage each) — `crates/sf-engine/src/front/world_tour.rs:434`, `crates/sf-engine/src/era_fight/world_tour.rs:125`
- [ ] World Tour DEFENSE 0..5 (-4% damage taken each) — `crates/sf-engine/src/front/world_tour.rs:435`, `crates/sf-engine/src/era_fight/world_tour.rs:130`
- [ ] World Tour SPEED 0..5 (+3% walk and dash each) — `crates/sf-engine/src/front/world_tour.rs:436`, `crates/sf-engine/src/era_fight/world_tour.rs:186`
- [ ] Perk VITAL SPIRIT: slow health recovery while neutral — `crates/sf-engine/src/world_tour/native.rs:74`
- [ ] Perk METER SURGE: faster meter gain and a starting stock — `crates/sf-engine/src/world_tour/native.rs:75`
- [ ] Perk GUARD MASTER: no chip, less guard pushback — `crates/sf-engine/src/world_tour/native.rs:76`
- [ ] Perk AIR GUARD: air blocking — `crates/sf-engine/src/world_tour/native.rs:77`
- [ ] Perk ISM PLUS: meter costs reduced by a quarter — `crates/sf-engine/src/world_tour/native.rs:78`

### 1987 cabinet DIP switches (Faithful cabinet screen), rule-relevant

- [ ] CONTINUATION (stage limit or none) — `crates/sf-engine/src/front/faithful.rs:73`
- [ ] BUY-IN — `crates/sf-engine/src/front/faithful.rs:75`
- [ ] DIFFICULTY (Easy, Normal, Difficult, Very Difficult) — `crates/sf-engine/src/front/faithful.rs:88`
- [ ] ROUND TIME 100/150/200/250 — `crates/sf-engine/src/front/faithful.rs:94`
- [ ] COUNTRY COUNT 2 or 4 — `crates/sf-engine/src/front/faithful.rs:102`
- [ ] TEST MODE (the cabinet's service screen) — `crates/sf-engine/src/front/faithful.rs:103`

### Training mode

- [ ] Opponent: CPU (Fair CPU under overhaul presets, the 1987 CPU under Faithful) — `crates/sf-engine/src/front/menu.rs:96`, `crates/sf-engine/src/front/session.rs:1204`
- [ ] Opponent: DUMMY (stands still unless a drill, Show or Try drives it) — `crates/sf-engine/src/front/menu.rs:97`, `crates/sf-engine/src/front/fight.rs:206` (`FightKind`)
- [ ] Health cannot reach zero — `crates/sf-engine/src/fighter.rs:95` (`TRAINING_HEALTH_FLOOR`)
- [ ] Round clock never counts down, under every preset — `crates/sf-engine/src/tasks.rs:3514`
- [ ] Health refills automatically after 60 frames out of hit and guard — `crates/sf-engine/src/training.rs:55` (`TRAINING_REFILL_FRAMES`)
- [ ] RESET POSITIONS — `crates/sf-engine/src/front/menu.rs:104`, `crates/sf-engine/src/front/fight.rs:1215`
- [ ] PRESET switch during the fight (Definitive, Competitive, Footsies; never Faithful) — `crates/sf-engine/src/front/pause.rs:57` (`LIVE_PRESETS`)
- [ ] HOLD COMBO on/off: last combo count stays on screen — `crates/sf-engine/src/front/menu.rs:108`, `crates/sf-engine/src/front/fight.rs:945`
- [ ] FILL METERS on/off — `crates/sf-engine/src/front/menu.rs:109`, `crates/sf-engine/src/front/fight.rs:952`
- [ ] DRILL: ANTI-AIR — `crates/sf-engine/src/utility/training.rs:22`
- [ ] DRILL: WHIFF PUNISH — `crates/sf-engine/src/utility/training.rs:23`
- [ ] DRILL: THROW TECH (offered only when both styles throw and can be teched) — `crates/sf-engine/src/utility/training.rs:24`, `crates/sf-engine/src/front/fight.rs:1501`
- [ ] DRILL: DEFENSE — `crates/sf-engine/src/utility/training.rs:25`
- [ ] Drill success target and fix prompts (ANTI-AIR EARLIER, HIT IN THE AIR, BAIT THE WHIFF, PUNISH SOONER, PRESS LP+LK, HOLD DOWN-BACK, HOLD BACK) — `crates/sf-engine/src/utility/training.rs:29` (`target`), `crates/sf-engine/src/utility/training.rs:238`
- [ ] TRIAL 1 to 5: combo trials per fighter and style (the dummy crouches in trial 2) — `crates/sf-engine/src/utility/training.rs:349` (`for_fighter_era`), `crates/sf-engine/src/front/fight.rs:1588`
- [ ] MOVES list: SHOW a move (the game performs it) — `crates/sf-engine/src/front/moves.rs:62`
- [ ] MOVES list: TRY a move (coach watches your attempt) — `crates/sf-engine/src/front/moves.rs:63`
- [ ] Coach fixes: TOO SLOW, MISSED x, PRESS x SOONER, RELEASE x SOONER, BUTTON TOO EARLY, WAIT TO RECOVER and others — `crates/sf-engine/src/front/coach.rs:173`
- [ ] MOVE INPUTS notation: Arrows (default), Numpad, Words — `crates/sf-engine/src/moves.rs:275` (`InputNotation`)
- [ ] OVERLAYS: Off / Hitboxes / Frame meter / Both (also in other fight pause menus) — `crates/sf-engine/src/front/fight.rs:248` (`OverlayMode`)
- [ ] Hitbox display: pushbox, loose and tight hurtbox, invulnerable, melee hitbox, projectile hitbox — `crates/sf-engine/src/overlay.rs:1600` (`draw_boxes`)
- [ ] Frame meter: 60 cells per player (NEU, STR, ACT, REC, HIT, BLK, INV, CAN) with signed frame advantage — `crates/sf-engine/src/overlay.rs:29`, `crates/sf-engine/src/overlay.rs:127`
- [ ] Input and command-tracker panel per player (walk gate, button hold, motion progress) — `crates/sf-engine/src/overlay.rs:1770` (`draw_player_hud`)

### CPU opponent settings

- [ ] Fair CPU levels Easy, Normal, Hard, Very Hard from DIFFICULTY 1 to 4 — `crates/sf-engine/src/fair_cpu.rs:151` (`Level`), `crates/sf-engine/src/fair_cpu.rs:166`
- [ ] Fair CPU is used in Arcade and Training CPU under any preset but Faithful — `crates/sf-engine/src/front/session.rs:1204`
- [ ] (developer, `--stronger-cpu`) stronger Fair CPU — `crates/sf-game/src/main.rs:14`, `crates/sf-engine/src/config.rs:628` (`stronger_cpu`)
- *(information, not held: ruling 2, developer only)* (developer) P1 / P2 CPU STYLE rows: HOME — `crates/sf-engine/src/fair_cpu/style.rs:113`, `crates/sf-engine/src/front/settings.rs:957`
- *(information, not held: ruling 2, developer only)* (developer) CPU style RUSHDOWN — `crates/sf-engine/src/fair_cpu/style.rs:114`
- *(information, not held: ruling 2, developer only)* (developer) CPU style ZONING — `crates/sf-engine/src/fair_cpu/style.rs:115`
- *(information, not held: ruling 2, developer only)* (developer) CPU style FOOTSIES — `crates/sf-engine/src/fair_cpu/style.rs:116`
- *(information, not held: ruling 2, developer only)* (developer) CPU style TURTLE — `crates/sf-engine/src/fair_cpu/style.rs:117`
- *(information, not held: ruling 2, developer only)* (developer) CPU style GRAPPLER — `crates/sf-engine/src/fair_cpu/style.rs:118`

### Questions raised here

- Throws in Pure Footsies: the doc comment at `crates/sf-engine/src/combo/throw.rs:8` says throws are on in Pure Footsies, but `CoreToggles::for_preset` (`crates/sf-engine/src/config.rs:362`) sets `throws = false` there, and the cancel and combo docs describe their toggles as off in Pure Footsies. The line above follows the code. Which is intended?
- The `[tour]` keys are parsed, saved and sent over netplay, but I found no code outside `config.rs` that uses them to change play. Should they stay in the inventory?
- SF KESSEN grants "Versatile stocks" but I found no code that spends them. Is that content to carry, or unfinished?
- No dummy input recording/playback option and no separate damage-number display was found in Training (only the dummy, drills, trials, Show/Try and the replay takeover). Is that expected?
- CPU STYLE rows appear only with the developer switch `--stronger-cpu`; marked "(developer)". Keep them on the list?
- No target combos or normal-into-normal chains were found outside the Modern assist auto combo.
- Balanced Roster is listed as one line; does the sign-off need one line per tuning change (`crates/sf-engine/src/balanced_roster.rs:103`)?

## Modes and screens

### Modes
- [ ] Arcade Mode: one-player ladder run on the 1987 machine — `crates/sf-engine/src/front/menu.rs:199` (`MenuItem::Arcade`)
- [ ] Training against a CPU — `crates/sf-engine/src/front/session.rs:1209` (`FightKind::TrainingCpu`)
- [ ] Training CPU is Capcom's own CPU under Faithful 1987 and the Fair CPU under overhaul presets — `crates/sf-engine/src/front/session.rs:1204` (`fair_cpu`)
- [ ] Training against a dummy (second pad) — `crates/sf-engine/src/front/session.rs:1210` (`FightKind::TrainingDummy`)
- [ ] World Tour single-player campaign (unavailable under Faithful 1987) — `crates/sf-engine/src/front/menu.rs:201` (`MenuItem::WorldTour`)
- [ ] Dramatic Battle: two-on-one (unavailable under Faithful 1987) — `crates/sf-engine/src/front/menu.rs:202` (`MenuItem::DramaticBattle`)
- [ ] Local versus, two players — `crates/sf-engine/src/front/menu.rs:205` (`MenuItem::Local`)
- [ ] Local co-op Dramatic: two humans as allies against the boss — `crates/sf-engine/src/front/menu.rs:207` (`MenuItem::LocalCoopDramatic`)
- [ ] Online 1v1 versus (rollback netplay) — `crates/sf-engine/src/front/online.rs:281` (`RoomKind` "1V1 VERSUS")
- [ ] Online Dramatic 2v1 room with a guest Ally 2 — `crates/sf-engine/src/front/online.rs:307` ("DRAMATIC ALLY 2")
- [ ] Online spectating of a room — `crates/sf-engine/src/front/session/spectator.rs:63` (`step`)
- [ ] Replays of saved matches — `crates/sf-engine/src/front/menu.rs:193` (`MenuItem::Replays`)
- [ ] 1987 Cabinet mode: the faithful machine powered on with its own coin, start and service switches — `crates/sf-engine/src/front/menu.rs:195` (`MenuItem::Cabinet1987`)
- [ ] Faithful 1987 preset: original P1 Ryu / P2 Ken binding and 1987 flow — `crates/sf-engine/src/front/select.rs:249` (`bound`)
- [ ] Training picks both fighters in turn with one cursor: your fighter, then the CPU or dummy — `crates/sf-engine/src/front/select.rs:116` (`Picks::Sequential`)
- [ ] Bonus challengers are accepted only in Local and Training, not online or elsewhere — `crates/sf-engine/src/front/session.rs:1199` (bonus fight check)
- [ ] Bonus-challenger fights record no replay — `crates/sf-engine/src/front/session.rs:1362` (replay recording)

### Startup and ROM screens
- [ ] "ROM SET NOT FOUND" screen listing the set, every place looked in and why each failed — `crates/sf-engine/src/front/rom_missing.rs:187` (`render`)
- [ ] ROM-missing item: RETRY — `crates/sf-engine/src/front/menu.rs:118` (`MenuItem::Retry`)
- [ ] ROM-missing item: BROWSE FOLDER — `crates/sf-engine/src/front/menu.rs:119` (`MenuItem::BrowseRomFolder`)
- [ ] ROM-missing item: BROWSE ARCHIVE — `crates/sf-engine/src/front/menu.rs:120` (`MenuItem::BrowseRomArchive`)
- [ ] ROM-missing item: EXIT — `crates/sf-game/src/main.rs:691` (`MenuItem::Exit`)
- [ ] In-game ROM browser (pad only): USE THIS FOLDER, UP ONE FOLDER, sub-folders and ZIP/7z archives, problem notice — `crates/sf-engine/src/front/rom_browser.rs:116` (`rows`)
- [ ] 1987 boot warning screens, four text blocks typed in (seen in Cabinet mode) — `crates/sf-engine/src/tasks.rs:3406` (`start_warning_block`)
- [ ] Windows file dialog for BROWSE FOLDER ("Select the Street Fighter ROM folder") — `crates/sf-host/src/roms/picker.rs:58` (`BrowseKind::Folder`)
- [ ] Windows file dialog for BROWSE ARCHIVE (ZIP or 7z) — `crates/sf-host/src/roms/picker.rs:62` (`BrowseKind::Archive`)

### Title and attract
- [ ] Attract: ten-step scrolling intro sequence — `crates/sf-engine/src/tasks.rs:5060` (`attract_scroll_loop`)
- [ ] Attract: three title blocks — `crates/sf-engine/src/tasks.rs:5084` (`attract_title_block`)
- [ ] Attract: STREET FIGHTER title logo and title hold — `crates/sf-engine/src/front/attract.rs:112` (`TITLE_LOGO_BLOCK`)
- [ ] Attract: ranking (high score) table screen — `crates/sf-engine/src/tasks.rs:4716` (`attract_ranking_wait`)
- [ ] Attract: demo fight — `crates/sf-engine/src/tasks.rs:4696` (`attract_demo_setup`)
- [ ] Title shows " FREE PLAY " where the ROM shows INSERT COIN — `crates/sf-engine/src/front/attract.rs:24` (`FREE_PLAY`)
- [ ] Any start, confirm or attack button on the attract opens the Main Menu — `crates/sf-engine/src/front/session.rs:3173` (attract start)
- [ ] Edition branding on the title and main menu: prime accent and subtitle "The World Tournament" / "Anniversary Edition" — `crates/sf-engine/src/front/menu.rs:524` (subtitle drawing)
- [ ] Title art-pack pieces drawn over the logo — `crates/sf-engine/src/front/title_art.rs:83` (`TitleArt::from_pack`)
- [ ] Steam Deck "controls are in desktop mode" box on title, menus and pause (not on Windows) — `crates/sf-engine/src/front/deck_notice.rs:32` (`DeckNotice::lines`)
- [ ] Title theme music on the attract (overhaul preset, when the pack has it) — `crates/sf-engine/src/front/session.rs:2667` (`title_music`)
- [ ] Main menu and online lobby play a bonus-stage tune; select screens play the country-select tune (overhaul) — `crates/sf-engine/src/front/session.rs:2704` (`menu_music`)
- [ ] Ranking table set by an Arcade run stays in the attract for the session — `crates/sf-engine/src/front/session.rs:1767` (`arcade_over`)

### Main menu
- [ ] SINGLE PLAYER — `crates/sf-engine/src/front/menu.rs:191` (`MAIN`)
- [ ] MULTI PLAYER — `crates/sf-engine/src/front/menu.rs:192` (`MAIN`)
- [ ] REPLAYS — `crates/sf-engine/src/front/menu.rs:193` (`MAIN`)
- [ ] SETTINGS — `crates/sf-engine/src/front/menu.rs:194` (`MAIN`)
- [ ] 1987 (cabinet) — `crates/sf-engine/src/front/menu.rs:195` (`MAIN`)
- [ ] EXIT — `crates/sf-engine/src/front/menu.rs:196` (`MAIN`)
- [ ] Single Player submenu: ARCADE MODE — `crates/sf-engine/src/front/menu.rs:199` (`SINGLE`)
- [ ] Single Player submenu: TRAINING — `crates/sf-engine/src/front/menu.rs:200` (`SINGLE`)
- [ ] Single Player submenu: WORLD TOUR — `crates/sf-engine/src/front/menu.rs:201` (`SINGLE`)
- [ ] Single Player submenu: DRAMATIC BATTLE — `crates/sf-engine/src/front/menu.rs:202` (`SINGLE`)
- [ ] Multi Player submenu: LOCAL — `crates/sf-engine/src/front/menu.rs:205` (`MULTI`)
- [ ] Multi Player submenu: ONLINE — `crates/sf-engine/src/front/menu.rs:206` (`MULTI`)
- [ ] Multi Player submenu: LOCAL CO-OP DRAMATIC — `crates/sf-engine/src/front/menu.rs:207` (`MULTI`)
- [ ] Training "OPPONENT" submenu: CPU or DUMMY — `crates/sf-engine/src/front/menu.rs:209` (`TRAINING`)
- [ ] Unavailable items are greyed out — `crates/sf-engine/src/front/menu.rs:131` (`available`)
- [ ] Menus remember the cursor position — `crates/sf-engine/src/front/menu.rs:286` (saved positions)
- [ ] Notice line on menus for failures and refusals — `crates/sf-engine/src/front/session.rs:1283` (`notice`)
- [ ] Menu header lines SINGLE PLAYER, MULTI PLAYER and TRAINING on the submenus — `crates/sf-engine/src/front/menu.rs:348` (`header`)
- [ ] Up and down wrap and skip greyed items; Confirm or Start chooses; Back leaves — `crates/sf-engine/src/front/menu.rs:389` (`apply`)
- [ ] EXIT quits the game — `crates/sf-engine/src/front/session.rs:2557` (`MenuItem::Exit`)

### Settings: screen and Gameplay tab
- [ ] Settings screen with tabs GAMEPLAY, ROSTER, VIDEO, SOUND, CONTROLS, NETPLAY — `crates/sf-engine/src/front/settings.rs:807` (`TAB_NAMES`)
- [ ] RESET TAB row — `crates/sf-engine/src/front/settings.rs:998` (`rows_for`)
- [ ] Settings are saved on leaving the screen — `crates/sf-engine/src/front/session.rs:2593` (Back from Settings)
- [ ] PRESET: Definitive Overhaul, Faithful 1987, Classic Competitive, Pure Footsies 1987+, Custom — `crates/sf-engine/src/front/settings.rs:954` (`rows_for`)
- [ ] POSITIVE EDGE — `crates/sf-engine/src/front/settings.rs:818` (`TOGGLES`)
- [ ] NEGATIVE EDGE SPECIALS — `crates/sf-engine/src/front/settings.rs:819` (`TOGGLES`)
- [ ] RECOVERY BUFFER — `crates/sf-engine/src/front/settings.rs:820` (`TOGGLES`)
- [ ] RECOVERY WINDOW (0-30F) — `crates/sf-engine/src/front/settings.rs:821` (`TOGGLES`)
- [ ] LENIENT COMMANDS — `crates/sf-engine/src/front/settings.rs:822` (`TOGGLES`)
- [ ] COMMAND WINDOW (1-60F) — `crates/sf-engine/src/front/settings.rs:823` (`TOGGLES`)
- [ ] RELEASE GRACE (0-30F) — `crates/sf-engine/src/front/settings.rs:824` (`TOGGLES`)
- [ ] WALK CANCEL — `crates/sf-engine/src/front/settings.rs:825` (`TOGGLES`)
- [ ] ANYTIME JUMP ATTACKS — `crates/sf-engine/src/front/settings.rs:826` (`TOGGLES`)
- [ ] FAST PRE-JUMP — `crates/sf-engine/src/front/settings.rs:827` (`TOGGLES`)
- [ ] HIGH LOW BLOCK — `crates/sf-engine/src/front/settings.rs:828` (`TOGGLES`)
- [ ] BALANCED ROSTER — `crates/sf-engine/src/front/settings.rs:829` (`TOGGLES`)
- [ ] TRUE COMBOS — `crates/sf-engine/src/front/settings.rs:830` (`TOGGLES`)
- [ ] CANCELS — `crates/sf-engine/src/front/settings.rs:831` (`TOGGLES`)
- [ ] THROWS — `crates/sf-engine/src/front/settings.rs:832` (`TOGGLES`)
- [ ] CHIP DEATH — `crates/sf-engine/src/front/settings.rs:833` (`TOGGLES`)
- [ ] NO FIREBALL SLOWDOWN — `crates/sf-engine/src/front/settings.rs:834` (`TOGGLES`)
- [ ] REAL SECOND TIMER — `crates/sf-engine/src/front/settings.rs:835` (`TOGGLES`)
- [ ] FAIR CPU — `crates/sf-engine/src/front/settings.rs:836` (`TOGGLES`)
- [ ] CPU REACTION (0-30F) — `crates/sf-engine/src/front/settings.rs:837` (`TOGGLES`)
- [ ] MODERN PENALTY — `crates/sf-engine/src/front/settings.rs:838` (`TOGGLES`)
- *(information, not held: ruling 2, developer only)* CPU STYLE rows (developer) — `crates/sf-engine/src/front/settings.rs:956` (`rows_for`)
- [ ] DIFFICULTY (1-4) — `crates/sf-engine/src/front/settings.rs:959` (`rows_for`)
- [ ] ROUND TIME (100, 150, 200, 250) — `crates/sf-engine/src/front/settings.rs:1404` (round times)
- [ ] Tab left and tab right switch Settings tabs — `crates/sf-engine/src/front/settings.rs:1715` (`apply`)
- [ ] Version stamp at the top right of Settings — `crates/sf-engine/src/front/settings.rs:1803` (`short_stamp`)
- [ ] CPU style values HOME, RUSHDOWN, ZONING, FOOTSIES, TURTLE, GRAPPLER (developer rows) — `crates/sf-engine/src/fair_cpu/style.rs:113` (`PlayStyle`)

### Settings: Roster, Video, Sound, Controls, Netplay
- [ ] FULL CAST — `crates/sf-engine/src/front/settings.rs:963` (`rows_for`)
- [ ] FOUR COUNTRIES — `crates/sf-engine/src/front/settings.rs:964` (`rows_for`)
- [ ] BAN LIST: UNRESTRICTED, STANDARD TOURNAMENT, LOW TIER — `crates/sf-engine/src/front/settings.rs:965` (`rows_for`)
- [ ] WHAT-IF STYLES — `crates/sf-engine/src/front/settings.rs:966` (`rows_for`)
- [ ] BONUS CHALLENGERS row, shown greyed — `crates/sf-engine/src/front/settings.rs:967` (`rows_for`)
- [ ] SECRET RIVALS row, shown greyed — `crates/sf-engine/src/front/settings.rs:968` (`rows_for`)
- [ ] Video headings DISPLAY, MONITOR, MOTION and a display refresh-rate notice — `crates/sf-engine/src/front/settings.rs:221` (`refresh_notice`)
- [ ] MODE: FULLSCREEN (borderless) or WINDOWED — `crates/sf-engine/src/front/settings.rs:972` (`rows_for`)
- [ ] WINDOW SCALE — `crates/sf-engine/src/front/settings.rs:973` (`rows_for`)
- [ ] GAUGE ART: RULED, BLOCKS, PLATE — `crates/sf-engine/src/front/settings.rs:974` (`rows_for`)
- [ ] GAUGE LAYOUT: CLASSIC, COMPACT — `crates/sf-engine/src/front/settings.rs:975` (`rows_for`)
- [ ] ASPECT: TRUE 4:3, 4:3 INTEGER, SQUARE PIXELS, FILL — `crates/sf-engine/src/front/settings.rs:291` (`Aspect` labels)
- [ ] CRT LOOK (built-in, drop-in and saved looks, or OFF) — `crates/sf-engine/src/front/settings.rs:978` (`rows_for`)
- [ ] TUNE CRT LOOK > — `crates/sf-engine/src/front/settings.rs:979` (`rows_for`)
- [ ] VSYNC — `crates/sf-engine/src/front/settings.rs:981` (`rows_for`)
- [ ] FRAME DELAY — `crates/sf-engine/src/front/settings.rs:982` (`rows_for`)
- [ ] SCREEN SHAKE — `crates/sf-engine/src/front/settings.rs:983` (`rows_for`)
- [ ] Sound rows: MASTER, ANNOUNCER, FM, SAMPLES volumes — `crates/sf-engine/src/front/settings.rs:985` (`rows_for`)
- [ ] ANNOUNCER VOICE: RINGSIDE or JAPANESE — `crates/sf-engine/src/front/settings.rs:985` (`rows_for`)
- [ ] JUKEBOX row — `crates/sf-engine/src/front/settings.rs:985` (`rows_for`)
- [ ] P1 DEVICE and P2 DEVICE: AUTO, KEYBOARD, PAD 1, PAD 2 — `crates/sf-engine/src/front/settings.rs:987` (`rows_for`)
- [ ] P1 SCHEME and P2 SCHEME — `crates/sf-engine/src/front/settings.rs:989` (`rows_for`)
- [ ] MOVE INPUTS notation: ARROWS, NUMPAD, WORDS — `crates/sf-engine/src/moves.rs:275` (`InputNotation`)
- [ ] REBIND P1 — `crates/sf-engine/src/front/settings.rs:992` (`rows_for`)
- [ ] REBIND P2 — `crates/sf-engine/src/front/settings.rs:993` (`rows_for`)
- [ ] REBIND MENU (CONFIRM, BACK, START, TAB LEFT, TAB RIGHT, FILTER) — `crates/sf-engine/src/front/rebind.rs:42` (`MENU_INPUTS`)
- [ ] Rebind walk screen: prompt per input, KEY and PAD columns, "ESC KEEPS THE OLD ONE", duplicate warning — `crates/sf-engine/src/front/rebind.rs:200` (render)
- [ ] PLAYER TAG, typed with an on-screen character entry — `crates/sf-engine/src/front/settings.rs:1667` (tag entry)
- [ ] INPUT DELAY: AUTO or 0F-4F — `crates/sf-engine/src/front/settings.rs:129` (`InputDelay`)
- [ ] MAX ROLLBACK — `crates/sf-engine/src/front/settings.rs:996` (`rows_for`)
- [ ] WIRED ONLY — `crates/sf-engine/src/front/settings.rs:996` (`rows_for`)
- [ ] NETPLAY HUD: COMPACT, FULL, OFF — `crates/sf-engine/src/front/settings.rs:162` (`NetplayHud`)
- [ ] UDP PORT entry (1024 to 65535) — `crates/sf-engine/src/front/settings.rs:1652` (port entry)
- [ ] RELAY address entry — `crates/sf-engine/src/front/settings.rs:1660` (relay entry)
- [ ] Refresh notice "EVERY FRAME SHOWN ONCE/TWICE" for a suitable display — `crates/sf-engine/src/front/settings.rs:238` (`refresh_notice`)
- [ ] Refresh notice "SET YOUR DISPLAY TO 120 OR 60" — `crates/sf-engine/src/front/settings.rs:240` (`refresh_notice`)
- [ ] Refresh notice for VSYNC OFF, tearing possible — `crates/sf-engine/src/front/settings.rs:228` (`refresh_notice`)
- [ ] CRT look ARCADE CABINET (default) — `crates/sf-host/src/shaders.rs:32` (`BUILT_IN`)
- [ ] CRT look ARCADE CABINET (CURVED) — `crates/sf-host/src/shaders.rs:37` (`BUILT_IN`)
- [ ] CRT look CONSUMER TV — `crates/sf-host/src/shaders.rs:42` (`BUILT_IN`)
- [ ] CRT look PRO MONITOR — `crates/sf-host/src/shaders.rs:47` (`BUILT_IN`)
- [ ] CRT look CURVED TUBE — `crates/sf-host/src/shaders.rs:52` (`BUILT_IN`)
- [ ] CRT look NTSC RF — `crates/sf-host/src/shaders.rs:57` (`BUILT_IN`)
- [ ] CRT look 480i TV — `crates/sf-host/src/shaders.rs:62` (`BUILT_IN`)
- [ ] CRT look PAL TV — `crates/sf-host/src/shaders.rs:67` (`BUILT_IN`)
- [ ] CRT look HOME COMPUTER — `crates/sf-host/src/shaders.rs:72` (`BUILT_IN`)
- [ ] CRT look GREEN MONITOR — `crates/sf-host/src/shaders.rs:77` (`BUILT_IN`)
- [ ] CRT look HANDHELD LCD — `crates/sf-host/src/shaders.rs:82` (`BUILT_IN`)
- [ ] Player tag, port and relay text entry hints ("CONFIRM TO EDIT ...") — `crates/sf-engine/src/front/settings.rs:1884` (netplay hints)
- [ ] "CUSTOM RELAY BOTH PLAYERS SET THE SAME ONE" warning — `crates/sf-engine/src/front/settings.rs:1887` (netplay hints)
- [ ] Optional community room directory address `lobby_url`, set in settings.toml only (no menu row) (?) — `crates/sf-engine/src/front/settings.rs:727` (`lobby_url`)

### Jukebox screen
- [ ] JUKEBOX screen: assign player-supplied music files — `crates/sf-engine/src/front/jukebox.rs:387` (`render_with_title`)
- [ ] GLOBAL TRACK row — `crates/sf-engine/src/front/jukebox.rs:201` (`label`)
- [ ] MENU row: POWER AND TIMING — `crates/sf-engine/src/jukebox.rs:136` (`MENU_TRACKS`)
- [ ] MENU row: BREAK THE OBJECTS — `crates/sf-engine/src/jukebox.rs:137` (`MENU_TRACKS`)
- [ ] MENU row: BOTH, ALTERNATING — `crates/sf-engine/src/jukebox.rs:138` (`MENU_TRACKS`)
- [ ] STAGES section, one track per stage — `crates/sf-engine/src/front/jukebox.rs:182` (`rows`)
- [ ] FIGHTERS section, one track per fighter — `crates/sf-engine/src/front/jukebox.rs:186` (`rows`)
- [ ] CLEAR ALL row — `crates/sf-engine/src/front/jukebox.rs:206` (`label`)
- [ ] "NO TRACKS" and "THIS FILE IS NOT IN THE JUKEBOX FOLDER" notices — `crates/sf-engine/src/front/jukebox.rs:371` (`notice`)
- [ ] Track choices per row: GLOBAL, NATIVE, or a file from the jukebox folder — `crates/sf-engine/src/front/jukebox.rs:231` (`value`)
- [ ] Tab buttons jump ten track choices at a time — `crates/sf-engine/src/front/jukebox.rs:341` (`JUMP`)
- [ ] Accepted track files OGG, WAV, FLAC and tracker modules — `crates/sf-engine/src/jukebox.rs:61` (`TRACK_EXTENSIONS`)

### Tune CRT Look screen
- [ ] TUNE LOOK panel with section headings and one knob per shader parameter — `crates/sf-engine/src/front/tune.rs:58` (`TuneRow`)
- [ ] SAVE AS > with a typed name, name errors and replace confirmation — `crates/sf-engine/src/front/tune.rs:402` (`TuneRow::SaveAs`)
- [ ] RESET LOOK — `crates/sf-engine/src/front/tune.rs:403` (`TuneRow::ResetLook`)
- [ ] "SAVE THESE CHANGES AS A NEW LOOK?" YES/NO on leaving — `crates/sf-engine/src/front/tune.rs:773` (render)
- [ ] START hides the panel — `crates/sf-engine/src/front/tune.rs:770` (hint)
- [ ] Tab buttons jump between parameter sections — `crates/sf-engine/src/front/tune.rs:482` (`jump_section`)
- [ ] "NAME THIS LOOK" entry, up to 20 characters, pad or typed — `crates/sf-engine/src/front/tune.rs:779` (`NAME_MAX`)
- [ ] Name errors GIVE IT A NAME, TOO LONG, CAN'T BE USED — `crates/sf-engine/src/front/tune.rs:99` (name check)
- [ ] "THAT NAME IS TAKEN" notice — `crates/sf-engine/src/front/tune.rs:611` (message)
- [ ] "NO PARAMETERS" shown for a look with nothing to tune — `crates/sf-engine/src/front/tune.rs:739` (render)

### Replays
- [ ] MATCH REPLAYS list with time, fighters, style and mode, or "NO SAVED MATCHES" — `crates/sf-engine/src/front/replays.rs:48` (render)
- [ ] Replay mode labels ARCADE, ONLINE, VERSUS, ONLINE 2V1, 2V1, TRAINING, WORLD TOUR — `crates/sf-engine/src/front/replays.rs:73` (mode)
- [ ] The latest 20 replays are kept and saved to disk — `crates/sf-engine/src/replay/native.rs:18` (`REPLAY_LIMIT`)
- [ ] Playback seeking: left/right 1s, tab 5s, start pauses — `crates/sf-engine/src/front/session/replay.rs:406` (help line)
- [ ] Takeover of either side for a timed window, with banner and rewind — `crates/sf-engine/src/front/session/replay.rs:396` (banner)
- [ ] Replay pause box: RESUME, TAKEOVER P1, TAKEOVER P2, REWIND TO BOOKMARK, OVERLAYS, LOOK, QUIT TO REPLAYS — `crates/sf-engine/src/front/pause.rs:332` (replay items)
- [ ] Notices: replay stage unavailable, needs its original game data, cannot start, fight too long to save — `crates/sf-engine/src/front/session/replay.rs:220` (`watch_replay`)
- [ ] Replay list shows 8 matches per page — `crates/sf-engine/src/front/replays.rs:13` (`ROWS`)
- [ ] Replay titles "A VS B", "A & B VS C" and "X ARCADE RUN" — `crates/sf-engine/src/front/session/replay.rs:101` (titles)
- [ ] Unfinished fights shorter than 180 frames are not saved — `crates/sf-engine/src/front/session/replay.rs:181` (`finish_replay_recording`)
- [ ] Takeover window of 600 frames (10 seconds) — `crates/sf-engine/src/replay.rs:21` (`DEFAULT_TAKEOVER_WINDOW_FRAMES`)
- [ ] "TAKEOVER ENDED TAB L REWIND" prompt — `crates/sf-engine/src/front/session/replay.rs:404` (help line)
- [ ] Tab left rewinds while in a takeover branch — `crates/sf-engine/src/front/session/replay.rs:342` (`rewind`)
- [ ] Takeover of either side is played with the P1 controls — `crates/sf-engine/src/front/session/replay.rs:378` (input)

### Online lobby and net screens
- [ ] ONLINE LOBBY with MODE row: BROWSE ROOMS, HOST MATCH, DIRECT JOIN — `crates/sf-engine/src/front/online.rs:228` (render)
- [ ] Browse: WIRED ONLY filter — `crates/sf-engine/src/front/online.rs:238` (browse rows)
- [ ] Browse: REFRESH ROOMS — `crates/sf-engine/src/front/online.rs:239` (browse rows)
- [ ] Browse: JOIN AS PLAYER or SPECTATOR — `crates/sf-engine/src/front/online.rs:240` (browse rows)
- [ ] Browse: room list with CODE, HOST, MODE, RULESET, PING, RBF, JIT, LINK and room count — `crates/sf-engine/src/front/online.rs:242` (columns)
- [ ] Host: ROOM KIND (1V1 VERSUS or DRAMATIC 2V1) — `crates/sf-engine/src/front/online.rs:280` (host rows)
- [ ] Host: VISIBILITY (internet code, public LAN+lobby, private code only) — `crates/sf-engine/src/front/online.rs:282` (host rows)
- [ ] Host: WIRED ONLY — `crates/sf-engine/src/front/online.rs:287` (host rows)
- [ ] Host: OPEN ROOM and ROOM CODE display — `crates/sf-engine/src/front/online.rs:288` (host rows)
- [ ] Direct join: CODE / IP entry — `crates/sf-engine/src/front/online.rs:298` (direct rows)
- [ ] Direct join: JOIN AS player, spectator or Dramatic Ally 2, and JOIN — `crates/sf-engine/src/front/online.rs:310` (direct rows)
- [ ] Room code copy (CTRL+C) and paste (CTRL+V), Steam Deck keyboard hint — `crates/sf-engine/src/front/online.rs:314` (hints)
- [ ] Lobby status notices (waiting for challenger, connecting, opening room, invalid code) — `crates/sf-engine/src/front/online.rs:135` (notices)
- [ ] Connection rejection notices (wired only, data or art pack mismatch, room full, version mismatch, mode unavailable, rejected) — `crates/sf-engine/src/front/session.rs:1554` (reject notices)
- [ ] "PEER LEFT ROOM" / "LEFT ROOM" return to the lobby — `crates/sf-engine/src/front/session/netplay.rs:113` (leave notice)
- [ ] "DESYNC DETECTED AT FRAME n" — `crates/sf-engine/src/front/session/netplay.rs:149` (desync)
- [ ] Netplay HUD in fights: WAITING FOR PEER, ping, rollback, delay, link; Full adds jitter and advantage — `crates/sf-engine/src/front/session/netplay.rs:441` (`net_hud`)
- [ ] Online co-op waiting notices (host setting up, waiting for Ally 2 to ready or pick) — `crates/sf-engine/src/front/session/netplay.rs:561` (notices)
- [ ] Online pause box (reduced item list) — `crates/sf-engine/src/front/pause.rs:302` (online items)
- [ ] Online rematch vote line per player: REMATCH, RESELECT, LEAVE, WAITING... — `crates/sf-engine/src/front/after_match.rs:14` (`ITEMS`)
- [ ] Room list shows six rooms at a time and scrolls — `crates/sf-engine/src/front/online.rs:247` (room list)
- [ ] Room rulesets shown as DEFINITIVE, FAITHFUL, CLASSIC, FOOTSIES, CUSTOM — `crates/sf-engine/src/front/online.rs:251` (ruleset labels)
- [ ] Room modes shown as 2V1, 1V1 or SPEC — `crates/sf-engine/src/front/online.rs:258` (mode)
- [ ] Code entry by pad: "UP/DN CHAR L/R PLACE START ERASE CONFIRM DONE", up to 32 characters — `crates/sf-engine/src/front/online.rs:324` (hint)
- [ ] Clipboard notices "ROOM CODE COPIED" / "CLIPBOARD UNAVAILABLE" — `crates/sf-engine/src/front/session.rs:1468` (`room_code_copy_result`)
- [ ] Paste notices "NO ROOM CODE ON CLIPBOARD" and "ROOM CODE PASTED" — `crates/sf-engine/src/front/online.rs:110` (paste)
- [ ] Joining a room already in a match joins as spectator — `crates/sf-engine/src/front/online.rs:386` (join kind)
- [ ] LAN room code SF1-XXXX-XXXX with optional port suffix (default port 7000), or raw IP:PORT — `crates/sf-engine/src/netplay.rs:62` (`encode_room_code`)
- [ ] Up to 4 spectators in a room (6 members) — `crates/sf-engine/src/netplay/transport.rs:7` (`MAX_SPECTATORS`)
- [ ] Spectators see the host's picks on select and stage screens, and late joiners are caught up — `crates/sf-engine/src/front/session/spectator.rs:168` (`net_spectator_tick`)
- [ ] Spectator at the after-match box can only leave ("LEFT ROOM") — `crates/sf-engine/src/front/session/netplay.rs:216` (`net_after_match_input`)
- [ ] Online rematch: both REMATCH goes to stage select, otherwise back to fighter select — `crates/sf-engine/src/front/session/netplay.rs:282` (`net_vote_decision`)
- [ ] Back from the online stage screen returns both players to fighter select — `crates/sf-engine/src/front/session/netplay.rs:363` (`net_stage_back`)
- [ ] Online player always uses the P1 controls — `crates/sf-engine/src/front/session/netplay.rs:1098` (`local_inputs`)
- [ ] "ROOM COULD NOT BE OPENED" notice — `crates/sf-engine/src/front/session/netplay.rs:198` (notice)
- [ ] "CO-OP FIGHT COULD NOT START" notice — `crates/sf-engine/src/front/session/netplay.rs:517` (notice)
- [ ] "MATCH STYLE IS UNAVAILABLE" return to lobby — `crates/sf-engine/src/front/session/netplay.rs:531` (notice)
- [ ] "CANCELLED" and "ROOM CLOSED" lobby notices — `crates/sf-engine/src/front/session.rs:2570` (notices)
- [ ] "DRAMATIC BATTLE REQUIRES SF1+" host refusal — `crates/sf-engine/src/front/session.rs:1631` (`online_host`)

### Fighter select
- [ ] PLAYER SELECT screen with two rows of six (the twelve), VS centre and large portrait frames — `crates/sf-engine/src/front/select.rs:745` (title)
- [ ] Side labels P1/P2, P1/CPU or P1/DUMMY — `crates/sf-engine/src/front/select.rs:832` (labels)
- [ ] Arcade one-player select — `crates/sf-engine/src/front/select.rs:315` (`arcade`)
- [ ] Local two-player select, both choosing at once — `crates/sf-engine/src/front/select.rs:77` (`TWO_PLAYERS`)
- [ ] "SF1+" caption on fighters needing the art pack — `crates/sf-engine/src/front/select.rs:305` (caption)
- [ ] Banned or unavailable fighters greyed per side — `crates/sf-engine/src/front/select.rs:251` (`allowed`)
- [ ] Roster filter "SHOW EVERYONE" / "SHOW THE TWELVE" with hint (only when a bonus wave is released) — `crates/sf-engine/src/front/select.rs:759` (filter hint)
- [ ] Wide roster layout for released bonus challengers (none released in this build) — `crates/sf-video/src/background_bank.rs:176` (`RELEASED_WAVES`)
- [ ] Style card after a fighter pick: era row (SF1+, SF2, SFZ, SF3, SF4, SF5, SF6, KESSEN, SF1987) — `crates/sf-engine/src/front/style_card.rs:13` (`ERA_ORDER`)
- [ ] Style card: revision row (87+, WW, CE, HF, SUPER, ST, NG, 2I, 3S, S1, AE, CE, DRIVE, KESSEN) — `crates/sf-engine/src/front/style_card.rs:379` (`revision_label`)
- [ ] Style card: loadout row (ISMs, Super Arts, Ultras, V-Skill/V-Trigger and others) — `crates/sf-engine/src/front/style_card.rs:399` (`loadout_label`)
- [ ] Style card: Confirm locks the style, Back closes the card or unlocks the pick — `crates/sf-engine/src/front/select.rs:651` (`apply_side_action`)
- [ ] Style card loadout labels SA I-III, SA I, SA II, SA III, ULTRA W, VS / VT pairs, BALANCED, VERSATILE — `crates/sf-engine/src/front/style_card.rs:399` (`loadout_label`)
- [ ] "{NAME} NEEDS THE SF1+ ART PACK" and "{NAME} IS NOT AVAILABLE" refusals — `crates/sf-engine/src/front/session.rs:1292` (notice)
- [ ] Arcade-style 1P / 2P cursor graphics (overhaul) — `crates/sf-engine/src/front/select.rs:896` (cursor drawing)
- [ ] Filter button (keyboard Tab, pad Triangle) switches the roster filter — `crates/sf-engine/src/front/session.rs:3242` (`select_filter`)

### Stage select
- [ ] STAGE SELECT grid (not for Arcade or Faithful 1987), with stage owner and place caption — `crates/sf-engine/src/front/stage_select.rs:298` (title)
- [ ] "P{n} PICKS" line; the loser picks the next stage on rematch — `crates/sf-engine/src/front/stage_select.rs:309` (picker)
- [ ] RANDOM ("ANY STAGE") tile — `crates/sf-engine/src/front/stage_select.rs:325` (random caption)
- [ ] Cursor starts on the opponent's home stage, or on the stage just played — `crates/sf-engine/src/front/stage_select.rs:116` (`open`)
- [ ] Only the picking side's inputs move the stage cursor in two-player fights — `crates/sf-engine/src/front/stage_select.rs:157` (`apply_side`)
- [ ] Large backdrop preview above a grid of stage tiles with owner names — `crates/sf-engine/src/front/stage_select.rs:297` (`render_screen`)
- [ ] "STAGE DATA IS UNAVAILABLE" notice — `crates/sf-engine/src/front/session.rs:2465` (notice)

### Dramatic Battle setup
- [ ] DRAMATIC BATTLE / LOCAL CO-OP DRAMATIC setup screen — `crates/sf-engine/src/front/dramatic_select.rs:223` (header)
- [ ] MATCHUP row including "CUSTOM 2V1" — `crates/sf-engine/src/front/dramatic_select.rs:241` (custom)
- [ ] Rivalry TWIN DRAGONS: Ryu and Ken vs Sagat — `crates/sf-engine/src/front/dramatic_select.rs:28` (`RIVALRIES`)
- [ ] Rivalry TEMPLE SCHISM: Retsu and Geki vs Gen — `crates/sf-engine/src/front/dramatic_select.rs:35` (`RIVALRIES`)
- [ ] Rivalry AMERICAN HEAVYWEIGHTS: Joe and Mike vs Birdie — `crates/sf-engine/src/front/dramatic_select.rs:42` (`RIVALRIES`)
- [ ] Rivalry ROYAL GUARD: Birdie and Eagle vs Sagat — `crates/sf-engine/src/front/dramatic_select.rs:49` (`RIVALRIES`)
- [ ] Rivalry MUAY THAI COUP: Adon and Ryu vs Sagat — `crates/sf-engine/src/front/dramatic_select.rs:56` (`RIVALRIES`)
- [ ] Rivalry FINAL TRIAL: Ryu and Sagat vs Gen — `crates/sf-engine/src/front/dramatic_select.rs:63` (`RIVALRIES`)
- [ ] ERA STYLE row (PER FIGHTER or one of seven revisions) — `crates/sf-engine/src/front/dramatic_select.rs:242` (style value)
- [ ] LIFEBAR row: SHARED or INDEPENDENT — `crates/sf-engine/src/front/dramatic_select.rs:72` (`ROWS`)
- [ ] FRIENDLY FIRE row — `crates/sf-engine/src/front/dramatic_select.rs:72` (`ROWS`)
- [ ] START FIGHT row — `crates/sf-engine/src/front/dramatic_select.rs:72` (`ROWS`)
- [ ] Picks SELECT ALLY 1, ALLY 2 and BOSS — `crates/sf-engine/src/front/dramatic_select.rs:79` (`PICK_TITLES`)
- [ ] Guest Ally 2 screen for online co-op — `crates/sf-engine/src/front/dramatic_select.rs:369` (`DramaticGuest`)
- [ ] Lineup line "A & B VS C" for the chosen matchup — `crates/sf-engine/src/front/dramatic_select.rs:233` (lineup)
- [ ] Guest Ally 2 screen lists ally 1, boss, stage, lifebar and friendly fire — `crates/sf-engine/src/front/dramatic_select.rs:463` (details)
- [ ] Guest status CONFIRM ALLY 2 (with style when the ally is fixed) / WAITING FOR HOST — `crates/sf-engine/src/front/dramatic_select.rs:475` (status)
- [ ] "DRAMATIC BATTLE STYLE IS UNAVAILABLE" notice — `crates/sf-engine/src/front/session.rs:1283` (notice)
- [ ] "NO ALLY 2 FIGHTERS ARE AVAILABLE" notice — `crates/sf-engine/src/front/session.rs:1395` (notice)

### World Tour
- [ ] Travel-map screen with routes, locked and unlocked nodes, stars for cleared, blinking cursor — `crates/sf-engine/src/front/world_tour.rs:237` (`draw_routes`)
- [ ] Footer: node title, XP reward or CLEAR, opponents, rule, fighter and style, RPG line, controls — `crates/sf-engine/src/front/world_tour.rs:321` (`draw_footer`)
- [ ] "TOUR FIGHTER" select with style card — `crates/sf-engine/src/front/world_tour.rs:174` (`render_with_title`)
- [ ] RPG STATS box: RPG BOOSTS on/off — `crates/sf-engine/src/front/world_tour.rs:433` (`draw_rpg`)
- [ ] RPG STATS box: ATTACK, DEFENSE, SPEED (0-5) bought and refunded with XP — `crates/sf-engine/src/front/world_tour.rs:434` (`draw_rpg`)
- [ ] RPG STATS box: PERK equip — `crates/sf-engine/src/front/world_tour.rs:437` (`draw_rpg`)
- [ ] Perks VITAL SPIRIT, METER SURGE, GUARD MASTER, AIR GUARD, ISM PLUS — `crates/sf-engine/src/world_tour/native.rs:72` (`Perk` names)
- [ ] Mission type: rival bout — `crates/sf-engine/src/front/world_tour.rs:341` (`RivalBout`)
- [ ] Mission type: survival gauntlet with health recovery — `crates/sf-engine/src/front/world_tour.rs:342` (`SurvivalGauntlet`)
- [ ] Mission type: time attack — `crates/sf-engine/src/front/world_tour.rs:346` (`TimeAttack`)
- [ ] Mission type: no blocking for P1 — `crates/sf-engine/src/front/world_tour.rs:347` (`NoBlocking`)
- [ ] Mission type: projectile defense — `crates/sf-engine/src/front/world_tour.rs:348` (`ProjectileDefense`)
- [ ] Mission type: combo only — `crates/sf-engine/src/front/world_tour.rs:351` (`ComboOnly`)
- [ ] Mission type: pure footsies — `crates/sf-engine/src/front/world_tour.rs:354` (`PureFootsies`)
- [ ] Mission type: era style mastery with a lent style — `crates/sf-engine/src/front/world_tour.rs:357` (`EraStyleMastery`)
- [ ] Mission type: 2v1 boss with an ally — `crates/sf-engine/src/front/world_tour.rs:360` (`DramaticBoss`)
- [ ] Mission jp-1 SHORINJI DOJO — `crates/sf-engine/src/world_tour/native.rs:171` (`NODES`)
- [ ] Mission jp-2 SHURIKEN DEFENSE — `crates/sf-engine/src/world_tour/native.rs:182` (`NODES`)
- [ ] Mission jp-3 SUPER TURBO — `crates/sf-engine/src/world_tour/native.rs:193` (`NODES`)
- [ ] Mission jp-4 NINJA SHOWDOWN — `crates/sf-engine/src/world_tour/native.rs:206` (`NODES`)
- [ ] Mission us-1 STREET RING — `crates/sf-engine/src/world_tour/native.rs:220` (`NODES`)
- [ ] Mission us-2 NO BLOCKING — `crates/sf-engine/src/world_tour/native.rs:231` (`NODES`)
- [ ] Mission us-3 ISM TRIAL — `crates/sf-engine/src/world_tour/native.rs:242` (`NODES`)
- [ ] Mission us-4 HEAVYWEIGHT BOUT — `crates/sf-engine/src/world_tour/native.rs:255` (`NODES`)
- [ ] Mission cn-1 GREAT WALL — `crates/sf-engine/src/world_tour/native.rs:269` (`NODES`)
- [ ] Mission cn-2 COMBO TRIAL — `crates/sf-engine/src/world_tour/native.rs:280` (`NODES`)
- [ ] Mission cn-3 THIRD STRIKE — `crates/sf-engine/src/world_tour/native.rs:291` (`NODES`)
- [ ] Mission cn-4 ASSASSIN SHOWDOWN — `crates/sf-engine/src/world_tour/native.rs:304` (`NODES`)
- [ ] Mission en-1 PUNK GAUNTLET — `crates/sf-engine/src/world_tour/native.rs:318` (`NODES`)
- [ ] Mission en-2 PURE FOOTSIES — `crates/sf-engine/src/world_tour/native.rs:331` (`NODES`)
- [ ] Mission en-3 ULTRA TRIAL — `crates/sf-engine/src/world_tour/native.rs:342` (`NODES`)
- [ ] Mission en-4 PUNK BOSS — `crates/sf-engine/src/world_tour/native.rs:355` (`NODES`)
- [ ] Mission th-1 THAI GAUNTLET — `crates/sf-engine/src/world_tour/native.rs:369` (`NODES`)
- [ ] Mission th-2 GRAND FINALE — `crates/sf-engine/src/world_tour/native.rs:382` (`NODES`)
- [ ] "MISSION CLEARED" notice — `crates/sf-engine/src/front/session/world_tour.rs:177` (`finish_world_tour_match`)
- [ ] "MISSION FAILED" notice — `crates/sf-engine/src/front/session/world_tour.rs:157` (`finish_world_tour_match`)
- [ ] Winning the finale plays the ending — `crates/sf-engine/src/front/session/world_tour.rs:174` (`start_world_tour_ending`)
- [ ] World Tour progress is saved between sessions — `crates/sf-engine/src/world_tour/native.rs:414` (`WorldTourProfile`)
- [ ] Map controls: left/right/up/down pick a node, Confirm fights, Back to menu — `crates/sf-engine/src/front/world_tour.rs:102` (`apply_at`)
- [ ] Tab left opens fighter/style select, tab right opens RPG stats — `crates/sf-engine/src/front/world_tour.rs:106` (`apply_at`)
- [ ] RPG STATS box shows XP, XP per level and a help line per row — `crates/sf-engine/src/front/world_tour.rs:429` (`draw_rpg`)
- [ ] "WORLD TOUR STAGE IS UNAVAILABLE" notice — `crates/sf-engine/src/front/session/world_tour.rs:72` (notice)
- [ ] "NEEDS THE SF1+ ART PACK" refusal for a World Tour mission — `crates/sf-engine/src/front/session/world_tour.rs:61` (notice)
- [ ] Quitting a mission from pause returns to the map — `crates/sf-engine/src/front/session.rs:2201` (quit)

### Arcade and 1987 cabinet flow
- [ ] Start screen after coins (Cabinet mode) — `crates/sf-engine/src/tasks.rs:4552` (`start_screen_entry`)
- [ ] Two-country select (Japan / USA) — `crates/sf-engine/src/tasks.rs:4792` (`country_select_start`)
- [ ] Four-country select (Japan, USA, China, England), always under overhaul presets — `crates/sf-engine/src/tasks.rs:4873` (`country_select4_start`)
- [ ] Travel map with the flight between countries — `crates/sf-engine/src/tasks.rs:7510` (`travel_map_start`)
- [ ] Country intro screen — `crates/sf-engine/src/tasks.rs:7532` (`country_intro_start`)
- [ ] Opponent intro / VS screen (ROM Ryu vs Ken screen under Faithful) — `crates/sf-engine/src/tasks.rs:7580` (`opponent_intro_start`)
- [ ] Built VS screens with busts and names for the chosen pair under overhaul presets — `crates/sf-engine/src/tasks.rs:6515` (`picked_vs`)
- [ ] Evil Ryu VS screens — `crates/sf-game/src/evil_ryu_vs.rs:13` (`install`)
- [ ] M. Bison VS screen art — `crates/sf-game/src/bison_vs.rs:101` (`add_vs_screens`)
- [ ] Round announcement, walk-in and FIGHT! — `crates/sf-engine/src/tasks.rs:4465` (`Flow::Intro`)
- [ ] Round result text naming the winner — `crates/sf-engine/src/front/fight.rs:116` (`RESULTS`)
- [ ] Time-over judgement and draw text — `crates/sf-engine/src/tasks.rs:6324` (`time_over_judge`)
- [ ] Double KO — `crates/sf-engine/src/tasks.rs:6375` (`double_ko_start`)
- [ ] Time and vitality bonus tally — `crates/sf-engine/src/tasks.rs:7418` (`tally_time`)
- [ ] Extra deciding round after a drawn third round (REAL SECOND TIMER rule) — `crates/sf-engine/src/tasks.rs:6464` (`three_rounds`)
- [ ] Match-won screen with the winner's card — `crates/sf-engine/src/tasks.rs:7471` (`win_screen_start`)
- [ ] Power/timing bonus stage with "PUSH PUNCH BUTTON" and BONUS PTS. (two versions) — `crates/sf-engine/src/tasks.rs:5469` (`bonus_japan_start`)
- [ ] "BREAK THE OBJECTS" bonus stage with 10-second timer (two versions) — `crates/sf-engine/src/tasks.rs:5824` (`bonus_stage1_start`)
- [ ] Second-player join: "A NEW CHALLENGER ENTERS THE RING!" then versus (Cabinet mode) — `crates/sf-engine/src/tasks.rs:7639` (challenger text block `0x15ba2`)
- [ ] Continue countdown; in Arcade, Start continues for free within the ROM's continue limit — `crates/sf-engine/src/front/fight.rs:1691` (free continue)
- [ ] Game over screen — `crates/sf-engine/src/tasks.rs:6121` (`game_over_screen`)
- [ ] Versus game over when a match has no winner — `crates/sf-engine/src/tasks.rs:6101` (`versus_game_over`)
- [ ] High-score name entry with countdown — `crates/sf-engine/src/tasks.rs:5343` (`name_entry_start`)
- [ ] Ranking table with the new entry blinking; kept for the session — `crates/sf-engine/src/front/session.rs:1767` (`arcade_over`)
- [ ] Arcade's game over returns to the attract — `crates/sf-engine/src/front/session.rs:1767` (`arcade_over`)
- [ ] Attract-mode INSERT COIN blinking text on the cabinet — `crates/sf-engine/src/tasks.rs:7889` (`watch`)
- *(information, not held: ruling 2, developer only)* "UNTRANSLATED BRANCH" notice if a fight reaches code that was not translated (developer) — `crates/sf-engine/src/front/session.rs:1900` (`abandon`)

### Endings and win quotes
- [ ] Ending: five-scene country montage — `crates/sf-engine/src/tasks.rs:5900` (`ending_start`)
- [ ] Ending: "RYU" stand-in montage card — `crates/sf-engine/src/tasks.rs:5930` (`ending_montage_card`)
- [ ] Ending: typed congratulatory message (ROM text for Ryu, Ken and Faithful) — `crates/sf-engine/src/tasks.rs:5962` (`ending_message_start`)
- [ ] Ending: composite portrait and home stage for each of the ten bosses — `crates/sf-video/src/ending_screens.rs:64` (`add_ending_screens`)
- [ ] Ending: Retsu epilogue — `crates/sf-engine/src/arcade.rs:143` (`ending_epilogue`)
- [ ] Ending: Geki epilogue — `crates/sf-engine/src/arcade.rs:144` (`ending_epilogue`)
- [ ] Ending: Joe epilogue — `crates/sf-engine/src/arcade.rs:145` (`ending_epilogue`)
- [ ] Ending: Mike epilogue — `crates/sf-engine/src/arcade.rs:146` (`ending_epilogue`)
- [ ] Ending: Lee epilogue — `crates/sf-engine/src/arcade.rs:147` (`ending_epilogue`)
- [ ] Ending: Gen epilogue — `crates/sf-engine/src/arcade.rs:148` (`ending_epilogue`)
- [ ] Ending: Birdie epilogue — `crates/sf-engine/src/arcade.rs:149` (`ending_epilogue`)
- [ ] Ending: Eagle epilogue — `crates/sf-engine/src/arcade.rs:150` (`ending_epilogue`)
- [ ] Ending: Adon epilogue — `crates/sf-engine/src/arcade.rs:151` (`ending_epilogue`)
- [ ] Ending: Sagat epilogue — `crates/sf-engine/src/arcade.rs:152` (`ending_epilogue`)
- [ ] Ending: eight typed staff blocks and closing hold — `crates/sf-engine/src/tasks.rs:6000` (`ending_staff_block`)
- [ ] Arcade win quotes, one pair of lines for each of the twelve — `crates/sf-engine/src/arcade.rs:104` (`win_quote_lines`)
- [ ] Separate Thailand finale win quote for each of the twelve — `crates/sf-engine/src/arcade.rs:108` (`finale`)
- [ ] ROM win quotes where no roster quote applies (Faithful, versus) — `crates/sf-engine/src/tasks.rs:7031` (`text_block` fallback)

### Secret and special events
- [ ] Satsui awakening: in the final round of a Ryu vs Sagat Arcade finale (overhaul, full cast), Ryu becomes Evil Ryu, on player or CPU side — `crates/sf-engine/src/tasks.rs:6421` (`start_satsui_awakening`)
- [ ] HUD names the awakened fighter EVIL RYU — `crates/sf-engine/src/front/fight.rs:1712` (`fighter_display_name`)
- [ ] Raging Demon screen blackout with sparks (awakening and playtests; red-tinted for Kage II) — `crates/sf-engine/src/front/fight.rs:1913` (`render_demon_blackout`)

### HUD
- [ ] Health bars — `crates/sf-engine/src/tasks.rs:6784` (`health_bars`)
- [ ] Separate Ally 2 life bar in Dramatic with independent bars — `crates/sf-engine/src/front/fight.rs:1995` (`draw_ally_lifebar`)
- [ ] Round timer, drawn again under the health bars (hidden in Training) — `crates/sf-engine/src/front/fight.rs:127` (`TIME_X`)
- [ ] Timer urgency accent for the last 10 counts — `crates/sf-engine/src/front/fight/timer_motion.rs:77` (`accent`)
- [ ] Round-win markers (hidden in Training) — `crates/sf-engine/src/tasks.rs:6822` (`round_markers`)
- [ ] Fighter names in place of PLAYER1 / PLAYER2 / ENEMY (1987 labels under Faithful) — `crates/sf-engine/src/front/fight.rs:107` (`LABELS`)
- [ ] Score, shown only in Arcade — `crates/sf-engine/src/front/fight.rs:1782` (`SCORE_ROW`)
- [ ] K.O. lettering and motion (overhaul presets) — `crates/sf-engine/src/front/fight.rs:1336` (`hud_round`)
- [ ] Era gauges in the bottom corners, per fighter and style, P1 and P2 — `crates/sf-video/src/era_hud.rs:408` (`draw`)
- [ ] Ally 2 gauge in Dramatic — `crates/sf-engine/src/front/fight.rs:1376` (ally2 gauge)
- [ ] Gauge label SUPER — `crates/sf-video/src/era_hud/signature.rs:182` (`label`)
- [ ] Gauge label CUSTOM — `crates/sf-video/src/era_hud/signature.rs:183` (`label`)
- [ ] Gauge labels A-ISM, V-ISM, X-ISM — `crates/sf-video/src/era_hud/signature.rs:184` (`label`)
- [ ] Gauge label GUARD — `crates/sf-video/src/era_hud/signature.rs:187` (`label`)
- [ ] Gauge label SUPER ART — `crates/sf-video/src/era_hud/signature.rs:188` (`label`)
- [ ] Gauge label REVENGE — `crates/sf-video/src/era_hud/signature.rs:189` (`label`)
- [ ] Gauge label EX / CA — `crates/sf-video/src/era_hud/signature.rs:190` (`label`)
- [ ] Gauge labels V-GAUGE and V-TRIGGER — `crates/sf-video/src/era_hud/signature.rs:191` (`label`)
- [ ] Gauge labels DRIVE and BURNOUT — `crates/sf-video/src/era_hud/signature.rs:193` (`label`)
- [ ] Gauge label VERSATILE (Kessen) — `crates/sf-video/src/era_hud/signature.rs:195` (`label`)
- [ ] Combo counter: large number over HITS — `crates/sf-video/src/callouts.rs:875` (`draw_combo`)
- [ ] Training combo DAMAGE line — `crates/sf-video/src/callouts.rs:867` (`damage_line`)
- [ ] Super stage dim — `crates/sf-video/src/callouts.rs:931` (`dim`)
- [ ] Call-out SUPER — `crates/sf-video/src/callouts.rs:148` (words)
- [ ] Call-out COUNTER — `crates/sf-video/src/callouts.rs:149` (words)
- [ ] Call-out PUNISH COUNTER — `crates/sf-video/src/callouts.rs:150` (words)
- [ ] Call-out PERFECT PARRY — `crates/sf-video/src/callouts.rs:151` (words)
- [ ] Call-out BURNOUT — `crates/sf-video/src/callouts.rs:152` (words)
- [ ] Call-out CRUSH COUNTER — `crates/sf-video/src/callouts.rs:153` (words)
- [ ] Call-out ALPHA COUNTER — `crates/sf-video/src/callouts.rs:154` (words)
- [ ] Call-out CUSTOM COMBO — `crates/sf-video/src/callouts.rs:155` (words)
- [ ] Call-out FIRST ATTACK — `crates/sf-video/src/callouts.rs:156` (words)
- [ ] Call-out REVERSAL — `crates/sf-video/src/callouts.rs:157` (words)
- [ ] Call-out PERFECT — `crates/sf-video/src/callouts.rs:158` (words)
- [ ] Call-out GUARD CRUSH — `crates/sf-engine/src/front/fight.rs:2557` (`CalloutKind::Move`)
- [ ] Call-out PARRY — `crates/sf-engine/src/fighter.rs:7811` (`CalloutKind::Move`)
- [ ] Call-outs naming moves as they come out — `crates/sf-engine/src/era_fight/sf5.rs:1157` (`CalloutKind::Move`)
- [ ] "PAD DISCONNECTED" / "CONTROLLER DISCONNECTED" notice — `crates/sf-engine/src/front/session.rs:1942` (notice)
- [ ] Training Show input strip, "WAIT" until the fighter is free — `crates/sf-engine/src/front/show.rs:200` (`strip`)
- [ ] Training Try input strip with steps lighting up — `crates/sf-engine/src/front/coach.rs:407` (`strip`)
- [ ] Drill strip: drill name and completed/target count — `crates/sf-engine/src/utility/training.rs:291` (`strip`)
- [ ] Combo trial strip in the chosen move notation — `crates/sf-engine/src/utility/training.rs:707` (`strip`)
- [ ] Round-win marker award animation (overhaul) — `crates/sf-engine/src/front/fight/round_motion.rs:94` (`MarkerCue`)
- [ ] New move effects in place of the arcade sparks under Definitive Overhaul, outside Dramatic Battle (no option) — `crates/sf-engine/src/front/fight.rs:1165` (`move_effects_on`)
- [ ] Flash and burn tints on fighters during certain moves and states — `crates/sf-engine/src/front/fight.rs:2029` (`era_sprite_tints`)
- [ ] Lifebar damage trail on heavy hits (overhaul) — `crates/sf-engine/src/front/fight/lifebar.rs:41` (`LifebarTrails`)
- [ ] Era gauge spend effects (overhaul) — `crates/sf-engine/src/front/fight/gauge_effects.rs:138` (`GaugeEffects`)
- [ ] Impact presentation: screen jolt and bursts on mat and wall slams, sparks on heavy hits — `crates/sf-engine/src/front/fight.rs:2163` (`surface_impacts`)
- [ ] Gauges lift when the frame meter is on — `crates/sf-engine/src/overlay.rs:79` (`gauge_lift`)

### Pause menu and after-match menu
- [ ] Pause opens only while a round is live, with Start (Esc or Backspace on keyboard) — `crates/sf-engine/src/front/session.rs:1937` (`can_pause`)
- [ ] Pause: RESUME — `crates/sf-engine/src/front/pause.rs:311` (fight items)
- [ ] Pause: MOVES — `crates/sf-engine/src/front/pause.rs:311` (fight items)
- [ ] Pause: RESTART ROUND (Training shows RESET POSITIONS) — `crates/sf-engine/src/front/session.rs:2116` (restart/reset)
- [ ] Pause: OVERLAYS (OFF, HITBOXES, FRAME METER, BOTH) — `crates/sf-engine/src/front/fight.rs:277` (`OverlayMode` labels)
- [ ] Pause: LOOK — `crates/sf-engine/src/front/session.rs:2071` (live look)
- [ ] Pause: GAUGE ART — `crates/sf-engine/src/front/session.rs:2085` (live gauge art)
- [ ] Pause: GAUGE LAYOUT — `crates/sf-engine/src/front/session.rs:2099` (live layout)
- [ ] Pause: QUIT TO MENU with "QUIT?" NO/YES — `crates/sf-engine/src/front/pause.rs:508` (quit confirm)
- [ ] Pause: TRAINING item opening the training box — `crates/sf-engine/src/front/pause.rs:321` (training items)
- [ ] After-match menu: REMATCH — `crates/sf-engine/src/front/after_match.rs:14` (`ITEMS`)
- [ ] After-match menu: RESELECT — `crates/sf-engine/src/front/after_match.rs:14` (`ITEMS`)
- [ ] After-match menu: MENU — `crates/sf-engine/src/front/after_match.rs:14` (`ITEMS`)
- [ ] Either player's Start, or Esc/Backspace, opens pause; a pad's Circle does not — `crates/sf-engine/src/front/session.rs:1970` (`play_input`)
- [ ] Pause box: left/right cycles OVERLAYS, LOOK, GAUGE ART, GAUGE LAYOUT; Back or Start resumes — `crates/sf-engine/src/front/pause.rs:417` (`apply_input`)
- [ ] Move list MOVES row is greyed for a fighter with no list — `crates/sf-engine/src/front/pause.rs:264` (`enabled`)
- [ ] Online pause items RESUME, MOVES, OVERLAYS, LOOK, GAUGE ART, GAUGE LAYOUT, QUIT TO MENU (no restart) — `crates/sf-engine/src/front/pause.rs:302` (`ONLINE`)
- [ ] Replay pause: QUIT TO REPLAYS asks "QUIT?" — `crates/sf-engine/src/front/pause.rs:407` (`apply_input`)

### Training
- [ ] Health refills, health floor and stopped clock — `crates/sf-engine/src/tasks.rs:7654` (`training_refill`)
- [ ] Training box PRESET (cycles DEFINITIVE, COMPETITIVE, FOOTSIES; FAITHFUL or CUSTOM only shown if the fight started on them, and the first step goes to DEFINITIVE) — `crates/sf-engine/src/front/pause.rs:57` (`LIVE_PRESETS`)
- [ ] Training box HOLD COMBO — `crates/sf-engine/src/front/session.rs:2153` (hold combo)
- [ ] Training box FILL METERS — `crates/sf-engine/src/front/session.rs:2162` (fill meters)
- [ ] Training box DRILL — `crates/sf-engine/src/front/session.rs:2171` (drill)
- [ ] Drill ANTI-AIR — `crates/sf-engine/src/utility/training.rs:22` (drill labels)
- [ ] Drill WHIFF PUNISH — `crates/sf-engine/src/utility/training.rs:23` (drill labels)
- [ ] Drill THROW TECH — `crates/sf-engine/src/utility/training.rs:24` (drill labels)
- [ ] Drill DEFENSE — `crates/sf-engine/src/utility/training.rs:25` (drill labels)
- [ ] Training box TRIAL: combo trials 1 to 5 with an input strip — `crates/sf-engine/src/front/fight.rs:1551` (`set_combo_trial`)
- [ ] Alpha 2 feint on Start instead of pausing — `crates/sf-engine/src/front/session.rs:1978` (`try_alpha2_feint`)
- [ ] Hitbox viewer with per-player readout (walk gate, INV, button latches, motion trackers) — `crates/sf-engine/src/overlay.rs:1770` (`draw_player_hud`)
- [ ] Frame meter for P1 and P2 (NEU STR ACT REC HIT BLK INV CAN) — `crates/sf-engine/src/overlay.rs:129` (cell labels)
- [ ] Signed frame advantage figure — `crates/sf-engine/src/overlay.rs:1717` (`format_advantage`)
- [ ] Training box items step with left/right or Confirm; Back returns to the pause box; Start resumes — `crates/sf-engine/src/front/pause.rs:143` (`TrainingBox::apply`)
- [ ] Anti-air drill messages ANTI-AIR EARLIER, HIT IN THE AIR — `crates/sf-engine/src/utility/training.rs:238` (drill results)
- [ ] Whiff punish drill messages BAIT THE WHIFF, PUNISH SOONER — `crates/sf-engine/src/utility/training.rs:242` (drill results)
- [ ] Throw tech drill message PRESS LP+LK — `crates/sf-engine/src/utility/training.rs:259` (drill results)
- [ ] Defense drill messages such as HOLD DOWN-BACK, HOLD BACK — `crates/sf-engine/src/utility/training.rs:264` (drill results)
- [ ] Drill goals: 5 successes, 3 for DEFENSE — `crates/sf-engine/src/utility/training.rs:29` (`target`)
- [ ] THROW TECH drill is offered only when both sides can throw — `crates/sf-engine/src/front/fight.rs:1501` (`drill_available`)
- [ ] Combo trials differ by fighter and era style (1-5) — `crates/sf-engine/src/utility/training.rs:460` (trial steps)
- [ ] Evil Ryu and M. Bison have their own combo trials — `crates/sf-engine/src/utility/training.rs:484` (`challenger_trial`)
- [ ] Trial message CANCEL FASTER — `crates/sf-engine/src/utility/training.rs:702` (`observe`)
- [ ] Trial 2 makes the dummy crouch — `crates/sf-engine/src/front/fight.rs:1588` (`trial_dummy_crouches`)
- [ ] Show and Try fill the meter the move needs, then give it back — `crates/sf-engine/src/front/fight.rs:1620` (`begin_meter_practice`)
- [ ] A finished Show turns into a Try of the same move — `crates/sf-engine/src/front/fight.rs:2462` (show end)
- [ ] During Show or Try the other side attacks or lets itself be approached when the move needs it — `crates/sf-engine/src/front/fight.rs:1636` (`practice_opponent`)
- [ ] Hitbox viewer box kinds: push, hurt (loose and tight), invulnerable, attack and projectile — `crates/sf-engine/src/overlay.rs:1600` (`draw_boxes`)

### Move lists
- [ ] Move list panel from the pause box, titled with the fighter's name — `crates/sf-engine/src/front/moves.rs:628` (`panel`)
- [ ] Sections SPECIALS, SUPER, SYSTEM, THROWS — `crates/sf-engine/src/moves.rs:45` (`MoveKind::SECTIONS`)
- [ ] COMMAND NORMALS heading — `crates/sf-engine/src/moves.rs:54` (`MoveKind::Normal`)
- [ ] NORMALS line — `crates/sf-engine/src/front/moves.rs:175` (`NORMALS_LINE`)
- [ ] Tabs for both fighters when two humans play (Local and co-op Dramatic) — `crates/sf-engine/src/front/session.rs:2001` (move list sides)
- [ ] Move choice SHOW: Training demonstrates the move — `crates/sf-engine/src/front/moves.rs:52` (`Choice`)
- [ ] Move choice TRY: Training coaches the player's attempt — `crates/sf-engine/src/front/moves.rs:52` (`Choice`)
- [ ] Coach miss messages and last-inputs strip — `crates/sf-engine/src/front/coach.rs:177` (fix messages)
- [ ] Evil Ryu and Kage move lists — `crates/sf-engine/src/front/moves.rs:203` (playtest lists)
- [ ] Move list for Ryu and Ken — `crates/sf-engine/src/moves.rs:1098` (`SHOTOS`)
- [ ] Move list for Retsu (overhaul) — `crates/sf-engine/src/moves.rs:1159` (`REGISTRY`)
- [ ] Move list for Geki (overhaul) — `crates/sf-engine/src/moves.rs:1173` (`REGISTRY`)
- [ ] Move list for Joe (overhaul) — `crates/sf-engine/src/moves.rs:1201` (`REGISTRY`)
- [ ] Move list for Mike (overhaul) — `crates/sf-engine/src/moves.rs:1228` (`REGISTRY`)
- [ ] Move list for Lee (overhaul) — `crates/sf-engine/src/moves.rs:1255` (`REGISTRY`)
- [ ] Move list for Gen (overhaul) — `crates/sf-engine/src/moves.rs:1282` (`REGISTRY`)
- [ ] Move list for Birdie (overhaul) — `crates/sf-engine/src/moves.rs:1309` (`REGISTRY`)
- [ ] Move list for Eagle (overhaul) — `crates/sf-engine/src/moves.rs:1336` (`REGISTRY`)
- [ ] Move list for Adon (overhaul) — `crates/sf-engine/src/moves.rs:1363` (`REGISTRY`)
- [ ] Move list for Sagat (overhaul) — `crates/sf-engine/src/moves.rs:1390` (`REGISTRY`)
- [ ] Move list for the bonus challenger Evil Ryu (not released) (?) — `crates/sf-engine/src/moves/challengers.rs:98` (`EVIL_RYU_SPECIALS`)
- [ ] Move list for the bonus challenger M. Bison, with SKULL DIVER follow-up (not released) (?) — `crates/sf-engine/src/moves/challengers.rs:141` (`BISON_SPECIALS`)
- [ ] Move list footer "UP DOWN SCROLLS" and scrolling — `crates/sf-engine/src/front/moves.rs:679` (`panel`)
- [ ] Move list hints "CONFIRM CHOOSES BACK DROPS IT" / "BACK RETURNS TO THE PAUSE BOX" — `crates/sf-engine/src/front/moves.rs:689` (`panel`)
- *(information, not held: ruling 2, developer only)* (developer) Playtest move list rows ASHURA SENKU FORWARD and BACKWARD — `crates/sf-engine/src/front/moves.rs:290` (`with_evil_ryu_moves`)
- *(information, not held: ruling 2, developer only)* (developer) Playtest move list row RAGING DEMON (SHUN GOKU SATSU for Kage II and SF6) — `crates/sf-engine/src/front/moves.rs:301` (`Line::RagingDemon`)
- *(information, not held: ruling 2, developer only)* (developer) Playtest move list rows EX RED FOCUS and FADC (SF4) — `crates/sf-engine/src/front/moves.rs:316` (`with_evil_ryu_moves`)
- *(information, not held: ruling 2, developer only)* (developer) Playtest move list row HADO NO KAMAE (FAKE) (Alpha 2) — `crates/sf-engine/src/front/moves.rs:342` (`with_evil_ryu_moves`)

### Developer switches a player can reach
- *(information, not held: ruling 2, developer only)* (developer) `--stage <name>` fixes the Local/Training stage and skips stage select — `crates/sf-game/src/main.rs:501` (`stage_arg`)
- *(information, not held: ruling 2, developer only)* (developer) `--stronger-cpu` stronger Fair CPU — `crates/sf-game/src/main.rs:466` (`with_stronger_cpu`)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-usf2` playtest — `crates/sf-game/src/main.rs:182` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-alpha2` playtest — `crates/sf-game/src/main.rs:183` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-alpha3-a` playtest — `crates/sf-game/src/main.rs:184` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-alpha3-v` playtest — `crates/sf-game/src/main.rs:185` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-alpha3-x` playtest — `crates/sf-game/src/main.rs:186` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-ae2012` playtest — `crates/sf-game/src/main.rs:187` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-ae2012-ultra2` playtest — `crates/sf-game/src/main.rs:188` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-usf4` playtest — `crates/sf-game/src/main.rs:189` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--kage-sfv` playtest — `crates/sf-game/src/main.rs:190` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--kage-sfv-ii` playtest — `crates/sf-game/src/main.rs:191` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--evil-ryu-sf6` playtest — `crates/sf-game/src/main.rs:192` (flags)
- *(information, not held: ruling 2, developer only)* (developer) `--roms <path>` names a ROM folder or archive — `crates/sf-game/src/main.rs:87` (`roms_arg`)
- *(information, not held: ruling 2, developer only)* (developer) `--console` live log — `crates/sf-game/src/main.rs:168` (flag)
- *(information, not held: ruling 2, developer only)* (developer) `--version` — `crates/sf-game/src/main.rs:173` (command)
- *(information, not held: ruling 2, developer only)* (developer) `smoke` host check — `crates/sf-game/src/main.rs:177` (command)
- *(information, not held: ruling 2, developer only)* (developer) Window title names the playtest ("... Playtest - Evil Ryu vs. Sagat") — `crates/sf-game/src/main.rs:62` (`evil_ryu_title`)
- *(information, not held: ruling 2, developer only)* (developer) Each playtest keeps its own settings folder — `crates/sf-game/src/main.rs:195` (`app_dir`)

### 1987 Cabinet setup screen and service mode
- [ ] "1987 CABINET" DIP switch screen — `crates/sf-engine/src/front/faithful.rs:203` (render)
- [ ] COINAGE A — `crates/sf-engine/src/front/faithful.rs:44` (`DIPS`)
- [ ] COINAGE B — `crates/sf-engine/src/front/faithful.rs:59` (`DIPS`)
- [ ] CONTINUATION (stage limit) — `crates/sf-engine/src/front/faithful.rs:73` (`DIPS`)
- [ ] BUY-IN (stage limit) — `crates/sf-engine/src/front/faithful.rs:75` (`DIPS`)
- [ ] DIFFICULTY: EASY, NORMAL, DIFFICULT, VERY DIFFICULT — `crates/sf-engine/src/front/faithful.rs:88` (`DIPS`)
- [ ] ROUND TIME: 100 to 250 — `crates/sf-engine/src/front/faithful.rs:94` (`DIPS`)
- [ ] FLIP SCREEN — `crates/sf-engine/src/front/faithful.rs:99` (`DIPS`)
- [ ] DEMO SOUNDS — `crates/sf-engine/src/front/faithful.rs:100` (`DIPS`)
- [ ] ATTRACT MUSIC — `crates/sf-engine/src/front/faithful.rs:101` (`DIPS`)
- [ ] COUNTRY COUNT: 2 or 4 — `crates/sf-engine/src/front/faithful.rs:102` (`DIPS`)
- [ ] TEST MODE — `crates/sf-engine/src/front/faithful.rs:103` (`DIPS`)
- [ ] POWER ON — `crates/sf-engine/src/front/faithful.rs:221` (render)
- [ ] Holding Esc for one second, with a progress bar, leaves the cabinet — `crates/sf-engine/src/front/faithful.rs:107` (`HOLD_HINT`)
- [ ] Cabinet keys: COIN 1, COIN 2, START 1, START 2, SERVICE 1 — `crates/sf-engine/src/front/rebind.rs:46` (`CABINET_INPUTS`)
- [ ] Service input, DIP and sound test screen (TEST MODE) — `crates/sf-engine/src/tasks.rs:2220` (`service_input`)
- [ ] Service test menu — `crates/sf-engine/src/tasks.rs:2404` (`service_menu`)
- [ ] Service test: crosshatch — `crates/sf-engine/src/tasks.rs:2531` (`CrosshatchEntry`)
- [ ] Service test: colour bar — `crates/sf-engine/src/tasks.rs:2537` (`ColorBarEntry`)
- [ ] Service test: character test / attribute matrix — `crates/sf-engine/src/tasks.rs:2543` (`CharTest1Entry`)
- [ ] Service test: character ROM — `crates/sf-engine/src/tasks.rs:2549` (`CharRomEntry`)
- [ ] Service test: sprites — `crates/sf-engine/src/tasks.rs:2558` (`SpriteTestEntry`)
- [ ] Service test: scroll — `crates/sf-engine/src/tasks.rs:2567` (`ScrollTestEntry`)
- [ ] Service test: outputs — `crates/sf-engine/src/tasks.rs:2605` (`OutputTestEntry`)
- [ ] Coin and Start from a pad: Share is coin, Options is Start — `crates/sf-host/src/input.rs:321` (`frame_inputs_from`)

### Controls and hotkeys (player-reachable)
- [ ] Default P1 keys: arrows to move; A, S, D punches and Z, X, C kicks — `crates/sf-host/src/bindings.rs:55` (`DEFAULT_BINDINGS`)
- [ ] Default P2 keys: T, F, G, H to move; U, I, O punches and J, K, L kicks — `crates/sf-host/src/bindings.rs:60` (`DEFAULT_BINDINGS`)
- [ ] Default cabinet keys: 5 and 6 coins, 1 and 2 starts, 9 service — `crates/sf-host/src/bindings.rs:94` (cabinet)
- [ ] Default menu keys: Enter confirm, Backspace back, Space start, Q and E tabs, Tab filter — `crates/sf-host/src/bindings.rs:115` (menu)
- [ ] Default pad fight buttons: Square, Triangle, R1 punches and Cross, Circle, R2 kicks, D-pad to move — `crates/sf-host/src/bindings.rs:146` (pad)
- [ ] Default pad menu buttons: Cross, Circle, Options, L1, R1; Triangle filters — `crates/sf-host/src/bindings.rs:175` (menu pad)
- [ ] Esc is always Back and cannot be rebound — `crates/sf-host/src/input.rs:300` (`Key::Escape`)
- [ ] Held directions repeat in menus (after 20 frames, every 5) — `crates/sf-engine/src/front/session.rs:3268` (`HELD_REPEAT_DELAY`)
- [ ] CTRL+C / CTRL+V are taken only where the lobby accepts a room code — `crates/sf-host/src/keys.rs:222` (`room_code_key`)
- [ ] Closing the window quits — `crates/sf-host/src/gpu_window.rs:410` (`CloseRequested`)

### Questions raised here
- `crates/sf-engine/src/bonus_arcade.rs` (bonus-challenger arcade routes with Plank/Barrels/Drums/Glass bonus stages, secret rival intrusions, dialogue, ending panels) is referenced only by `lib.rs`; no screen or mode appears to reach it. Is it content to carry over? No lines were made for it.
- `arcade.rs` also holds `player_intro`, `rival_taunt` and one-line `win_quote` text for the twelve, with no caller found outside `arcade.rs` in the game (only the two-line `win_quote_lines` and `ending_epilogue` are used). Carry over or drop?
- No bonus challenger is released (`RELEASED_WAVES = 0`), so the wide select, the roster filter and Evil Ryu / M. Bison as selectable picks are not reachable, though wave 1 art (VS busts, stance tile) is loaded. Do they count as content for cut-over?
- The SECRET RIVALS and BONUS CHALLENGERS settings rows are greyed: must the new engine keep greyed rows?
- No colour select screen or colour choice was found (era style card only). Confirm this is expected.
- The "A NEW CHALLENGER" second-player join: the module note at `crates/sf-engine/src/tasks.rs:25` says challenger join is not translated, while the flow from `crates/sf-engine/src/tasks.rs:7639` and `watch` at `crates/sf-engine/src/tasks.rs:7889` implement it. I listed it under Cabinet mode from the code; it was not run. It appears unreachable from menu Arcade Mode (one-player setup), which I did not prove.
- The second bonus-stage versions, the later countries' bonus stages and the service test items were listed from code paths and comments, not from a run. Code comments at `crates/sf-engine/src/tasks.rs:4374` still call stages 1-4 "boundaries" although the dispatch below handles them.
- `sf-dev` (developer CLI), `sf-relay` (server) and `crates/sf-engine/src/ladder.rs` (a headless CPU rating ladder, not the Arcade ladder) were treated as not player-reachable. Should they be in the inventory?
- Is the Lifted engine flag (`--lifted`, later than the freeze) out of scope? It is not in the frozen checkout.
- The per-fighter move lines here are one per list, not one per move. Should the moves themselves be listed here, or are they covered by another section?
- Keyboard and pad default bindings are listed under "Controls and hotkeys". Do they belong in this section or in another?
- `lobby_url` (an HTTP room directory) is reachable only by editing settings.toml. Count it as content?
- `crates/sf-engine/src/replay.rs` also has `ReplayTakeoverSession`, apparently used by developer tooling rather than the replay screen; I did not prove either way and made no line for it.

## Picture and sound

### Stages (art and layout)

- [x] All fight art, sprites, stage maps, HUD font and 1987 screens are drawn from the player's own ROM set (none is committed) — `crates/sf-video/src/romset.rs:212` (`load_assets`) *(lifted: the host's `load_set` reads the player's set, and the copied proof draws the game from it against MAME; CT27, ADR-0066)*
- [ ] Stage Retsu (Japan): Retsu's 1987 stage, layout, palettes and tune read from ROM tables; used when Retsu is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:129` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Geki (Japan): Geki's 1987 stage, layout, palettes and tune read from ROM tables; used when Geki is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:130` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Joe (USA): Joe's 1987 stage, layout, palettes and tune read from ROM tables; used when Joe is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:131` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Mike (USA): Mike's 1987 stage, layout, palettes and tune read from ROM tables; used when Mike is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:132` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Lee (China): Lee's 1987 stage, layout, palettes and tune read from ROM tables; used when Lee is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:133` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Gen (China): Gen's 1987 stage, layout, palettes and tune read from ROM tables; used when Gen is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:134` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Birdie (England): Birdie's 1987 stage, layout, palettes and tune read from ROM tables; used when Birdie is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:135` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Eagle (England): Eagle's 1987 stage, layout, palettes and tune read from ROM tables; used when Eagle is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:136` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Adon (Thailand): Adon's 1987 stage, layout, palettes and tune read from ROM tables; used when Adon is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:137` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- [ ] Stage Sagat (Thailand): Sagat's 1987 stage, layout, palettes and tune read from ROM tables; used when Sagat is the 1987 ladder opponent and listed on the stage select — `crates/sf-video/src/rom_stages.rs:95` (`rom_stage`), `crates/sf-video/src/rom_stages.rs:45` (`PLACES`); theme `crates/sf-engine/src/theme.rs:138` (`stage_members`) *(lifted: drawn from the ROM's tables, fought as the opponent's home and chosen for a versus game, ADR-0066; open for its place on the stage select, phase 4)*
- *(information, not held: ruling 2, developer only)* Test stage `test-stage`: Joe's foreground over Geki's background, ROM pixels rearranged, plays the test theme; never listed to players, reached with `--stage test-stage` (developer) — `art/stages/test-stage.json:2` (`test-stage`)
- [ ] RANDOM pick on the stage select — `crates/sf-engine/src/front/stage_select.rs:60` (`RANDOM`)
- [ ] Half-size stage previews on the stage select, rendered from each stage's own backdrop — `crates/sf-video/src/stage_preview.rs:40` (`stage_preview`)
- [ ] VS screens for every pairing of the twelve, composed from ROM busts and nameplates (mirrored where the ROM has no such side) — `crates/sf-video/src/vs_screens.rs:301` (`add_vs_screens`)
- [ ] Ten boss ending views (the boss's VS portrait, turned right, over his home stage) — `crates/sf-video/src/ending_screens.rs:64` (`add_ending_screens`)
- [ ] World Tour campaign map: the 1987 travel map with 18 route markers — `crates/sf-engine/src/front/world_tour.rs:22` (`MARKERS`)
- [x] Japan bonus stage (power meter), 1987 ROM art, two copies — `crates/sf-engine/src/tasks.rs:3768` (`BonusJapanMeterStart`) *(lifted: both copies drawn against MAME in the copied proof, `bonus_japan`, `bonus_stage2` and `full_1p`; CT27)*
- [x] BREAK THE OBJECTS bonus stage, 1987 ROM art, two copies — `crates/sf-engine/src/tasks.rs:5824` (`bonus_stage1_start`) *(lifted: both copies drawn against MAME in the copied proof, `bonus_stage1`, `bonus_stage3` and `full_1p`; CT27)*

### Fighter palettes and tints

- [x] Each fighter's own 1987 ROM sprite palette — `crates/sf-video/src/stances.rs:38` (`STANCE_PALETTES`) *(lifted: each of the twelve, on either side, drawn in his table's row and compared with the old engine, ADR-0067)*
- [ ] Ryu mirror-match (P2) palette: A dark charcoal gi with a black belt, brown hair, headband, gloves and shoes: his gi greys step down and his reds turn to browns, as his hair is in Street Fighter Alpha — `art/palettes/ryu.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Ken mirror-match (P2) palette: A gold gi with his hair, wraps and belt as they are: only the red of his gi changes, to his golds and browns — `art/palettes/ken.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Retsu mirror-match (P2) palette: A saffron monk's robe, the classic Shaolin orange, with cream sleeves, trousers and belt and ochre shading: the maintainer's colours, not colours of his ROM palette. The robe's two dark greens turn to saffron and his pale greys to warm cream and ochre — `art/palettes/retsu.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Geki mirror-match (P2) palette: A grey ninja with blue wraps: his blue and his grey trade places — `art/palettes/geki.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Joe mirror-match (P2) palette: Grey trousers and red shoes: his red trousers and his grey shoes trade places — `art/palettes/joe.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Mike mirror-match (P2) palette: Brown trousers: his cyan trousers turn to the browns of his skin, and his red shirt, grey wraps and shoes stay as they are, so the open mouth in his hit poses keeps a red tongue — `art/palettes/mike.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Lee mirror-match (P2) palette: A grey shirt and blue trousers: his blue and his grey trade places — `art/palettes/lee.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Gen mirror-match (P2) palette: A pale grey robe with purple trim and purple shoes: his purple robe turns to his greys, and his red trim and shoes turn to purple — `art/palettes/gen.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Birdie mirror-match (P2) palette: Light khaki trousers and grey hair: his dark grey trousers turn to his khaki, and his khaki hair to grey — `art/palettes/birdie.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Eagle mirror-match (P2) palette: Navy suit trousers, the maintainer's choice and not a colour of his ROM palette: his four trouser browns turn to a dark navy ramp, and his white shirt stays — `art/palettes/eagle.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Adon mirror-match (P2) palette: Silver hair, red socks and red-trimmed shorts: his red hair and his grey socks trade places — `art/palettes/adon.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Sagat mirror-match (P2) palette: Grey shorts and purple wraps: his purple shorts and his grey wraps trade places — `art/palettes/sagat.json:6` (`pens`) *(lifted: drawn from a direct start and compared with the old engine, ADR-0067; open until a screen seats a fighter against himself)*
- [ ] Evil Ryu body colours (deeper skin, red eye, violet cloth, crimson) — `crates/sf-engine/src/bonus_palette.rs:62` (`BODY_PENS`)
- [ ] Evil Ryu second-side (mirror) colours: charcoal-brown cloth, dark rust trim — `crates/sf-engine/src/bonus_palette.rs:70` (`MIRROR_PENS`)
- [ ] Evil Ryu Shakunetsu red flame palette — `crates/sf-engine/src/bonus_palette.rs:75` (`SHAKUNETSU_PENS`)
- [ ] Evil Ryu red-eyed copy of Ryu's sprite sheet — `crates/sf-engine/src/bonus_palette.rs:85` (`EYE_PIXELS`)
- [ ] M. Bison's own colours (15 pens) — `art/bonus/bison.json:4` (`pens`)
- [ ] M. Bison second-side (mirror) colours: reds turned navy — `crates/sf-engine/src/data_bank/bison.rs:33` (`MIRROR_PENS`)
- [ ] Kage's 15 body colours (developer: Kage playtest) — `crates/sf-game/src/kage_frames.rs:54` (`KAGE_ART_PENS`)
- *(information, not held: ruling 2, developer only)* Kage's VS portrait colours (developer) — `crates/sf-game/src/evil_ryu_art.rs:47` (`KAGE_BUST_COLOURS`)
- [ ] Evil Ryu's VS portrait colours — `crates/sf-game/src/evil_ryu_art.rs:34` (`VS_PENS`)
- [ ] SF3-style tints: parry flash (blue, or red for red parry), EX flash, and the other SF3 state tint — `crates/sf-engine/src/era_fight/sf3.rs:464` (`sf3_tint`)
- [ ] SF4-style Focus tint and Evil Ryu's Metsu charge glow — `crates/sf-engine/src/era_fight/sf4.rs:472` (`sf4_tint`)
- [ ] SF5-style tints: evade cyan, V/install warm orange, Kage Senha armour and Rikudo reds — `crates/sf-engine/src/era_fight/sf5.rs:903` (`sf5_tint`)
- [ ] SF6-style tints: parry/rush green, armour pink, OD/install gold — `crates/sf-engine/src/era_fight/sf6.rs:310` (`sf6_tint`)
- [ ] Burnout: the fighter is drawn grey — `crates/sf-video/src/callouts.rs:952` (`grey`)
- [ ] What-if style tint — `crates/sf-engine/src/era_fight/what_if.rs:497` (`what_if_tint`)
- [ ] Coloured afterimage trails (Custom Combo blue, what-if, SF4 dash, SF5, Evil Ryu Ashura violet, SF6 green) — `crates/sf-engine/src/era_fight.rs:854` (`trail_color`)
- [ ] M. Bison flashes pale blue inside his Psycho Crusher flame — `crates/sf-engine/src/front/fight/move_effects.rs:205` (`PaletteTint`)
- [ ] Ken's burn tint on the fighter he sets alight — `crates/sf-engine/src/front/fight/move_effects.rs:208` (`burn_tint`)
- ~~(?) Costume choices per style (1987, SF2, Alpha, SF5, SF6) on the style screen; I found no drawing code that reads the choice — `crates/sf-engine/src/era.rs:657` (`costumes`)~~ *(struck, ruling 1: nothing draws the costume or palette choice)*
- ~~(?) Palette number 0-7 per style on the style screen; I found no drawing code that reads it — `crates/sf-engine/src/era.rs:250` (`PALETTES`)~~ *(struck, ruling 1: nothing draws the costume or palette choice)*

### HUD gauge colour sets (era palettes)

- [ ] Unified SUPER gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:155` (`palette`)
- [ ] SF2 SUPER gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:156` (`palette`)
- [ ] Alpha 1 SUPER gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:157` (`palette`)
- [ ] Alpha 2 SUPER and CUSTOM gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:158` (`palette`)
- [ ] A-ISM gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:159` (`palette`)
- [ ] V-ISM gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:160` (`palette`)
- [ ] X-ISM gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:161` (`palette`)
- [ ] A-ISM GUARD gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:162` (`palette`)
- [ ] V-ISM GUARD gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:163` (`palette`)
- [ ] X-ISM GUARD gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:164` (`palette`)
- [ ] SF3 New Generation SUPER ART gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:165` (`palette`)
- [ ] SF3 2nd Impact SUPER ART (different for P1 and P2) gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:166` (`palette`)
- [ ] SF3 3rd Strike SUPER ART gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:168` (`palette`)
- [ ] SF4 SUPER gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:169` (`palette`)
- [ ] SF4 REVENGE gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:170` (`palette`)
- [ ] SF5 EX / CA gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:171` (`palette`)
- [ ] SF5 V-GAUGE and V-TRIGGER gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:172` (`palette`)
- [ ] SF6 DRIVE gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:173` (`palette`)
- [ ] SF6 SUPER ART (different for P1 and P2) gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:174` (`palette`)
- [ ] KESSEN VERSATILE gauge colours and emblem — `crates/sf-video/src/era_hud/signature.rs:176` (`palette`)
- [ ] BURNOUT grey gauge colours — `crates/sf-video/src/era_hud/signature.rs:217` (`BURNOUT`)

### HUD art, call-outs and screen effects

- [ ] GAUGE ART RULED — `crates/sf-video/src/era_hud.rs:179` (`GaugeArt::Ruled`)
- [ ] GAUGE ART BLOCKS — `crates/sf-video/src/era_hud.rs:180` (`GaugeArt::Blocks`)
- [ ] GAUGE ART PLATE — `crates/sf-video/src/era_hud.rs:181` (`GaugeArt::Plate`)
- [ ] GAUGE LAYOUT CLASSIC — `crates/sf-video/src/era_hud.rs:227` (`GaugeLayout::Classic`)
- [ ] GAUGE LAYOUT COMPACT — `crates/sf-video/src/era_hud.rs:228` (`GaugeLayout::Compact`)
- [ ] On-screen call-out word SUPER — `crates/sf-video/src/callouts.rs:148` (`CalloutKind::word`)
- [ ] On-screen call-out word COUNTER — `crates/sf-video/src/callouts.rs:149` (`CalloutKind::word`)
- [ ] On-screen call-out word PUNISH COUNTER — `crates/sf-video/src/callouts.rs:150` (`CalloutKind::word`)
- [ ] On-screen call-out word PERFECT PARRY — `crates/sf-video/src/callouts.rs:151` (`CalloutKind::word`)
- [ ] On-screen call-out word BURNOUT — `crates/sf-video/src/callouts.rs:152` (`CalloutKind::word`)
- [ ] On-screen call-out word CRUSH COUNTER — `crates/sf-video/src/callouts.rs:153` (`CalloutKind::word`)
- [ ] On-screen call-out word ALPHA COUNTER — `crates/sf-video/src/callouts.rs:154` (`CalloutKind::word`)
- [ ] On-screen call-out word CUSTOM COMBO — `crates/sf-video/src/callouts.rs:155` (`CalloutKind::word`)
- [ ] On-screen call-out word FIRST ATTACK — `crates/sf-video/src/callouts.rs:156` (`CalloutKind::word`)
- [ ] On-screen call-out word REVERSAL — `crates/sf-video/src/callouts.rs:157` (`CalloutKind::word`)
- [ ] On-screen call-out word PERFECT — `crates/sf-video/src/callouts.rs:158` (`CalloutKind::word`)
- [ ] Combo counter: large white digits over HITS — `crates/sf-video/src/callouts.rs:739` (`NUMBER_PENS`)
- [ ] Super: stage dim and the move's name line — `crates/sf-video/src/callouts.rs:213` (`SUPER_DIM_FRAMES`)
- [ ] Alpha Counter: the side's gauge flashes — `crates/sf-video/src/callouts.rs:214` (`flash`)
- [ ] Countdown timer digit motion and accent — `crates/sf-engine/src/front/fight/timer_motion.rs:77` (`accent`)
- [ ] Lifebar damage trails — `crates/sf-engine/src/front/fight/lifebar.rs:41` (`LifebarTrails`)
- [ ] Round-start/round-end animation — `crates/sf-engine/src/front/fight/round_motion.rs:1`
- [ ] Gauge charge/spend effects — `crates/sf-engine/src/front/fight/gauge_effects.rs:1`
- [ ] Screen jolt on mat and wall slams (SCREEN SHAKE setting turns it off) — `crates/sf-engine/src/front/fight.rs:2166` (`MAT / WALL`)
- [ ] Surface-impact bursts on floor and wall hits — `crates/sf-video/src/compositor.rs:131` (`SurfaceImpactBurst`)
- [ ] Fighter select: cursor and entry motion, P1 blue and P2 red cursor colours — `crates/sf-engine/src/front/select/cursor.rs:8` (`COLORS`)
- [ ] Fighter select tiles show each fighter's stance, with large bust portraits — `crates/sf-video/src/stances.rs:127` (`decode_select_stances`), `crates/sf-video/src/busts.rs:98` (`decode_select_busts`)
- [ ] Stage select tile motion — `crates/sf-engine/src/front/stage_select/motion.rs:28` (`StageMotion`)
- [ ] Style card pick flash and pips — `crates/sf-engine/src/front/style_card.rs:316` (`FLASH`)
- [ ] Title logo on the Main Menu, borrowed from the ROM attract — `crates/sf-engine/src/front/attract.rs:117` (`TitleLogo`)
- [ ] FREE PLAY drawn over the attract where INSERT COIN blinks — `crates/sf-engine/src/front/attract.rs:32` (`FreePlay`)
- [ ] Application icon (Windows executable) — `crates/sf-game/assets/sf-game.ico`, `crates/sf-game/assets/sf-game.rc:1` (`SF1_PORT_ICON`)

### Screen looks (CRT LOOK)

- [ ] OFF: the sharp unfiltered picture — `crates/sf-engine/src/front/settings.rs:245` (`LOOK_OFF`)
- [ ] ARCADE CABINET (the default) look — `crates/sf-host/src/shaders.rs:33` (`BUILT_IN`), `shaders/looks/arcade-cabinet.slangp`
- [ ] ARCADE CABINET (CURVED) look — `crates/sf-host/src/shaders.rs:38` (`BUILT_IN`), `shaders/looks/arcade-cabinet-curved.slangp`
- [ ] CONSUMER TV look — `crates/sf-host/src/shaders.rs:43` (`BUILT_IN`), `shaders/looks/consumer-tv.slangp`
- [ ] PRO MONITOR look — `crates/sf-host/src/shaders.rs:48` (`BUILT_IN`), `shaders/looks/pro-monitor.slangp`
- [ ] CURVED TUBE look — `crates/sf-host/src/shaders.rs:53` (`BUILT_IN`), `shaders/looks/curved-tube.slangp`
- [ ] NTSC RF look — `crates/sf-host/src/shaders.rs:58` (`BUILT_IN`), `shaders/looks/ntsc-rf.slangp`
- [ ] 480i TV look — `crates/sf-host/src/shaders.rs:63` (`BUILT_IN`), `shaders/looks/480i-tv.slangp`
- [ ] PAL TV look — `crates/sf-host/src/shaders.rs:68` (`BUILT_IN`), `shaders/looks/pal-tv.slangp`
- [ ] HOME COMPUTER look — `crates/sf-host/src/shaders.rs:73` (`BUILT_IN`), `shaders/looks/home-computer.slangp`
- [ ] GREEN MONITOR look — `crates/sf-host/src/shaders.rs:78` (`BUILT_IN`), `shaders/looks/green-monitor.slangp`
- [ ] HANDHELD LCD look — `crates/sf-host/src/shaders.rs:83` (`BUILT_IN`), `shaders/looks/handheld-lcd.slangp`
- [ ] Drop-in looks: any `.slangp` under `%APPDATA%\sf1-port\shaders\` — `crates/sf-host/src/shaders.rs:118` (`find_drop_ins`)
- [ ] Saved looks written by TUNE CRT LOOK's SAVE AS — `crates/sf-host/src/shaders.rs:254` (`save_look`)
- [ ] TUNE CRT LOOK screen: live shader parameter tuning, RESET LOOK, SAVE AS — `crates/sf-engine/src/front/tune.rs:402` (`TuneRow`)
- [ ] Vendored RetroArch shader set shipped in the `shaders` folder beside the exe (Guest advanced incl. fast/fastest/NTSC/PAL, CRT-Royale full and fast, crt-geom, crt-beans, monoCRT, PSP LCD, blurs, includes, LUTs) — `shaders/README.md:11`, `crates/sf-game/build.rs:1`

### Other picture options (keys are the settings section's)

- [ ] ASPECT: TRUE 4:3 — `crates/sf-engine/src/front/settings.rs:293` (`Aspect::True4x3`)
- [ ] ASPECT: 4:3 INTEGER — `crates/sf-engine/src/front/settings.rs:294` (`Aspect::Integer4x3`)
- [ ] ASPECT: SQUARE PIXELS — `crates/sf-engine/src/front/settings.rs:295` (`Aspect::Square`)
- [ ] ASPECT: FILL — `crates/sf-engine/src/front/settings.rs:296` (`Aspect::Fill`)
- [ ] WINDOW SCALE — `crates/sf-engine/src/front/settings.rs:1237` (`Row::Scale`)
- [ ] MODE: FULLSCREEN or WINDOWED — `crates/sf-engine/src/front/settings.rs:1329` (`Row::Fullscreen`)
- [ ] VSYNC on/off — `crates/sf-engine/src/front/settings.rs:1244` (`Row::Vsync`)
- [ ] FRAME DELAY — `crates/sf-engine/src/front/settings.rs:1245` (`Row::FrameDelay`)
- [ ] SCREEN SHAKE on/off — `crates/sf-engine/src/front/settings.rs:1246` (`Row::ScreenShake`)

### Art packs and sprite overrides

- [ ] Art pack loader: a local `sf1-port-art` folder beside the ROMs overrides the bundled one; a missing or unapproved pose set keeps the ROM art — `crates/sf-host/src/art.rs:84` (`load_with_fallbacks`)
- [ ] Ryu added poses: 10 recipe poses, 2 of them generated sprites in `assets/sf1-port-art/ryu/` (the rest reused or pieced from ROM art) — `art/recipes/ryu.json:3`, `art/review/ryu.json`, `crates/sf-host/src/art.rs:21` (`RECIPES`)
- [ ] Ken added poses: 10 recipe poses, 2 of them generated sprites in `assets/sf1-port-art/ken/` (the rest reused or pieced from ROM art) — `art/recipes/ken.json:3`, `art/review/ken.json`, `crates/sf-host/src/art.rs:22` (`RECIPES`)
- [ ] Sagat added poses: 27 recipe poses, 15 of them generated sprites in `assets/sf1-port-art/sagat/` (the rest reused or pieced from ROM art) — `art/recipes/sagat.json:3`, `art/review/sagat.json`, `crates/sf-host/src/art.rs:23` (`RECIPES`)
- [ ] Retsu added poses: 27 recipe poses, 13 of them generated sprites in `assets/sf1-port-art/retsu/` (the rest reused or pieced from ROM art) — `art/recipes/retsu.json:3`, `art/review/retsu.json`, `crates/sf-host/src/art.rs:24` (`RECIPES`)
- [ ] Geki added poses: 29 recipe poses, 9 of them generated sprites in `assets/sf1-port-art/geki/` (the rest reused or pieced from ROM art) — `art/recipes/geki.json:3`, `art/review/geki.json`, `crates/sf-host/src/art.rs:25` (`RECIPES`)
- [ ] Joe added poses: 29 recipe poses, 9 of them generated sprites in `assets/sf1-port-art/joe/` (the rest reused or pieced from ROM art) — `art/recipes/joe.json:3`, `art/review/joe.json`, `crates/sf-host/src/art.rs:26` (`RECIPES`)
- [ ] Mike added poses: 22 recipe poses, 9 of them generated sprites in `assets/sf1-port-art/mike/` (the rest reused or pieced from ROM art) — `art/recipes/mike.json:3`, `art/review/mike.json`, `crates/sf-host/src/art.rs:27` (`RECIPES`)
- [ ] Lee added poses: 34 recipe poses, 12 of them generated sprites in `assets/sf1-port-art/lee/` (the rest reused or pieced from ROM art) — `art/recipes/lee.json:3`, `art/review/lee.json`, `crates/sf-host/src/art.rs:28` (`RECIPES`)
- [ ] Gen added poses: 32 recipe poses, 10 of them generated sprites in `assets/sf1-port-art/gen/` (the rest reused or pieced from ROM art) — `art/recipes/gen.json:3`, `art/review/gen.json`, `crates/sf-host/src/art.rs:29` (`RECIPES`)
- [ ] Birdie added poses: 33 recipe poses, 18 of them generated sprites in `assets/sf1-port-art/birdie/` (the rest reused or pieced from ROM art) — `art/recipes/birdie.json:3`, `art/review/birdie.json`, `crates/sf-host/src/art.rs:30` (`RECIPES`)
- [ ] Eagle added poses: 33 recipe poses, 16 of them generated sprites in `assets/sf1-port-art/eagle/` (the rest reused or pieced from ROM art) — `art/recipes/eagle.json:3`, `art/review/eagle.json`, `crates/sf-host/src/art.rs:31` (`RECIPES`)
- [ ] Adon added poses: 26 recipe poses, 11 of them generated sprites in `assets/sf1-port-art/adon/` (the rest reused or pieced from ROM art) — `art/recipes/adon.json:3`, `art/review/adon.json`, `crates/sf-host/src/art.rs:32` (`RECIPES`)
- [ ] M. Bison added poses: 68 recipe poses, all 68 of them sprites in `assets/sf1-port-art/bison/` — `art/recipes/bison.json:3`, `art/review/bison.json`, `crates/sf-host/src/art.rs:35` (`RECIPES`)
- [ ] Sagat's facing fix: eyepatch stays on his right eye facing left (new heads, fight frames and VS bust) — `crates/sf-video/src/facing.rs:155` (`FACING_FILES`)
- [ ] M. Bison VS bust — `assets/sf1-port-art/bison/vs-bust.png`, `crates/sf-game/src/bison_vs.rs:15` (`BUST`)
- [ ] M. Bison VS nameplate — `assets/sf1-port-art/bison/vs-nameplate.png`, `crates/sf-game/src/bison_vs.rs:16` (`NAMEPLATE`)
- [ ] Evil Ryu VS bust (also the large select portrait) — `assets/sf1-port-art/evil-ryu/vs-bust.png`, `crates/sf-game/src/main.rs:84` (`EVIL_RYU_VS_BUST`)
- [ ] Evil Ryu sprite `zugaihasatsu-1` — `assets/sf1-port-art/evil-ryu/zugaihasatsu-1.png`, `crates/sf-game/src/evil_ryu_art.rs:169` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `zugaihasatsu-2` — `assets/sf1-port-art/evil-ryu/zugaihasatsu-2.png`, `crates/sf-game/src/evil_ryu_art.rs:174` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `ryusokyaku-1` — `assets/sf1-port-art/evil-ryu/ryusokyaku-1.png`, `crates/sf-game/src/evil_ryu_art.rs:179` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `ryusokyaku-2` — `assets/sf1-port-art/evil-ryu/ryusokyaku-2.png`, `crates/sf-game/src/evil_ryu_art.rs:184` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `ashura-senku` — `assets/sf1-port-art/evil-ryu/ashura-senku.png`, `crates/sf-game/src/evil_ryu_art.rs:189` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `sgs-grab` — `assets/sf1-port-art/evil-ryu/sgs-grab.png`, `crates/sf-game/src/evil_ryu_art.rs:194` (`SATSUI_FRAMES`)
- [ ] Evil Ryu sprite `sgs-finish` — `assets/sf1-port-art/evil-ryu/sgs-finish.png`, `crates/sf-game/src/evil_ryu_art.rs:199` (`SATSUI_FRAMES`)
- [ ] Kage: 71 redrawn versions of Ryu's ROM poses, `assets/sf1-port-art/kage/rom-*.png` (grouped; developer: `--kage-sfv`, `--kage-sfv-ii`) — `crates/sf-game/src/kage_frames.rs:171` (`POSES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `senha-1` (developer) — `assets/sf1-port-art/kage/senha-1.png`, `crates/sf-game/src/kage_frames.rs:67` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `senha-2` (developer) — `assets/sf1-port-art/kage/senha-2.png`, `crates/sf-game/src/kage_frames.rs:72` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `ashura-senku` (developer) — `assets/sf1-port-art/kage/ashura-senku.png`, `crates/sf-game/src/kage_frames.rs:77` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `kurekijin-1` (developer) — `assets/sf1-port-art/kage/kurekijin-1.png`, `crates/sf-game/src/kage_frames.rs:82` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `kurekijin-2` (developer) — `assets/sf1-port-art/kage/kurekijin-2.png`, `crates/sf-game/src/kage_frames.rs:87` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `kurekijin-3` (developer) — `assets/sf1-port-art/kage/kurekijin-3.png`, `crates/sf-game/src/kage_frames.rs:92` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sekieiken-1` (developer) — `assets/sf1-port-art/kage/sekieiken-1.png`, `crates/sf-game/src/kage_frames.rs:97` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sekieiken-2` (developer) — `assets/sf1-port-art/kage/sekieiken-2.png`, `crates/sf-game/src/kage_frames.rs:102` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sekieiken-3` (developer) — `assets/sf1-port-art/kage/sekieiken-3.png`, `crates/sf-game/src/kage_frames.rs:107` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sekieiken-4` (developer) — `assets/sf1-port-art/kage/sekieiken-4.png`, `crates/sf-game/src/kage_frames.rs:112` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `misogi-1` (developer) — `assets/sf1-port-art/kage/misogi-1.png`, `crates/sf-game/src/kage_frames.rs:117` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `misogi-2` (developer) — `assets/sf1-port-art/kage/misogi-2.png`, `crates/sf-game/src/kage_frames.rs:122` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `misogi-3` (developer) — `assets/sf1-port-art/kage/misogi-3.png`, `crates/sf-game/src/kage_frames.rs:127` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `ryusokyaku-1` (developer) — `assets/sf1-port-art/kage/ryusokyaku-1.png`, `crates/sf-game/src/kage_frames.rs:132` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `ryusokyaku-2` (developer) — `assets/sf1-port-art/kage/ryusokyaku-2.png`, `crates/sf-game/src/kage_frames.rs:137` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sgs-grab` (developer) — `assets/sf1-port-art/kage/sgs-grab.png`, `crates/sf-game/src/kage_frames.rs:142` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `sgs-finish` (developer) — `assets/sf1-port-art/kage/sgs-finish.png`, `crates/sf-game/src/kage_frames.rs:147` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `zugaihasatsu-1` (developer) — `assets/sf1-port-art/kage/zugaihasatsu-1.png`, `crates/sf-game/src/kage_frames.rs:152` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `zugaihasatsu-2` (developer) — `assets/sf1-port-art/kage/zugaihasatsu-2.png`, `crates/sf-game/src/kage_frames.rs:157` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `tenmakujinkyaku-1` (developer) — `assets/sf1-port-art/kage/tenmakujinkyaku-1.png`, `crates/sf-game/src/kage_frames.rs:162` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage own-move sprite `tenmakujinkyaku-2` (developer) — `assets/sf1-port-art/kage/tenmakujinkyaku-2.png`, `crates/sf-game/src/kage_frames.rs:167` (`OWN_MOVES`)
- *(information, not held: ruling 2, developer only)* Kage VS bust (developer) — `assets/sf1-port-art/kage/vs-bust.png`, `crates/sf-game/src/evil_ryu_art.rs:43` (`KAGE_BUST`)
- [ ] 3.0 title word SUPER behind the logo (Super Street Fighter: Rising) — `assets/sf1-port-art/title/super.png`, `crates/sf-engine/src/front/title_art.rs:57` (`SUPER_RISING`)
- [ ] 3.0 title subtitle RISING under the logo — `assets/sf1-port-art/title/rising.png`, `crates/sf-engine/src/front/title_art.rs:58` (`SUPER_RISING`)

### Move effect sheets (new effect art)

- [ ] Landing dust effect — `crates/sf-video/src/move_effects/landing-dust-16px_strip7.png`, `crates/sf-video/src/move_effects.rs:18`
- [ ] Parry flash effect — `crates/sf-video/src/move_effects/parry-flash-16px_strip7.png`, `crates/sf-video/src/move_effects.rs:20`
- [ ] Ken's fist fire effect — `crates/sf-video/src/move_effects/ken-fire-16px_strip8.png`, `crates/sf-video/src/move_effects.rs:22`
- [ ] Ken's burn ignition and embers effect — `crates/sf-video/src/move_effects/ken-burn-16px_strip7.png`, `crates/sf-video/src/move_effects.rs:24`
- [ ] Denjin charge arcs in Ryu's hands effect — `crates/sf-video/src/move_effects/denjin-hands.png`, `crates/sf-video/src/move_effects/signature.rs:11`
- [ ] Denjin Hadoken projectile effect — `crates/sf-video/src/move_effects/denjin-projectile.png`, `crates/sf-video/src/move_effects/signature.rs:13`
- [ ] Denjin impact effect — `crates/sf-video/src/move_effects/denjin-impact.png`, `crates/sf-video/src/move_effects/signature.rs:15`
- [ ] Tiger Cannon shot effect — `crates/sf-video/src/move_effects/tiger-cannon.png`, `crates/sf-video/src/move_effects/signature.rs:17`
- [ ] Tiger impact ring effect — `crates/sf-video/src/move_effects/tiger-impact.png`, `crates/sf-video/src/move_effects/signature.rs:19`
- [ ] Gen's Zan'ei slash effect — `crates/sf-video/src/move_effects/zanei-impact.png`, `crates/sf-video/src/move_effects/signature.rs:21`
- [ ] Light hit spark effect — `crates/sf-video/src/move_effects/hit-light.png`, `crates/sf-video/src/move_effects/signature.rs:23`
- [ ] Medium hit spark effect — `crates/sf-video/src/move_effects/hit-medium.png`, `crates/sf-video/src/move_effects/signature.rs:25`
- [ ] Heavy hit spark effect — `crates/sf-video/src/move_effects/hit-heavy.png`, `crates/sf-video/src/move_effects/signature.rs:27`
- [ ] Drive Impact hit paint effect — `crates/sf-video/src/move_effects/drive-impact-hit.png`, `crates/sf-video/src/move_effects/signature.rs:29`
- [ ] Drive Impact guard arc effect — `crates/sf-video/src/move_effects/drive-impact-guard.png`, `crates/sf-video/src/move_effects/signature.rs:31`
- [ ] Slam dust effect — `crates/sf-video/src/move_effects/slam-dust.png`, `crates/sf-video/src/move_effects/signature.rs:33`
- [ ] M. Bison's thrown cape effect — `crates/sf-video/src/move_effects/bison-cape.png`, `crates/sf-video/src/move_effects/signature.rs:35`
- [ ] Psycho Shot ball effect — `crates/sf-video/src/move_effects/bison-psycho-shot.png`, `crates/sf-video/src/move_effects/signature.rs:40`
- [ ] Psycho Inferno pillar effect — `crates/sf-video/src/move_effects/bison-psycho-inferno.png`, `crates/sf-video/src/move_effects/signature.rs:42`
- [ ] Psycho Blast burst effect — `crates/sf-video/src/move_effects/bison-psycho-blast.png`, `crates/sf-video/src/move_effects/signature.rs:44`
- [ ] Shinku Hadoken in flight effect — `crates/sf-video/src/move_effects/shinku-flight.png`, `crates/sf-video/src/move_effects/power.rs:8`
- [ ] Metsu Hadoken in flight effect — `crates/sf-video/src/move_effects/metsu-flight.png`, `crates/sf-video/src/move_effects/power.rs:10`
- [ ] Shakunetsu in flight effect — `crates/sf-video/src/move_effects/shakunetsu-flight.png`, `crates/sf-video/src/move_effects/power.rs:12`
- [ ] Shinku impact effect — `crates/sf-video/src/move_effects/shinku-impact.png`, `crates/sf-video/src/move_effects/power.rs:14`
- [ ] Metsu impact effect — `crates/sf-video/src/move_effects/metsu-impact.png`, `crates/sf-video/src/move_effects/power.rs:16`
- [ ] Shakunetsu impact effect — `crates/sf-video/src/move_effects/shakunetsu-impact.png`, `crates/sf-video/src/move_effects/power.rs:18`
- [ ] Shin Shoryuken rise effect — `crates/sf-video/src/move_effects/shin-rise.png`, `crates/sf-video/src/move_effects/power.rs:20`
- [ ] Metsu Shoryuken rise effect — `crates/sf-video/src/move_effects/metsu-rise.png`, `crates/sf-video/src/move_effects/power.rs:22`
- [ ] Tiger Knee accent effect — `crates/sf-video/src/move_effects/tiger-knee.png`, `crates/sf-video/src/move_effects/power.rs:24`
- [ ] Tiger rising accent effect — `crates/sf-video/src/move_effects/tiger-rise.png`, `crates/sf-video/src/move_effects/power.rs:26`
- [ ] Drive Impact startup paint effect — `crates/sf-video/src/move_effects/drive-impact.png`, `crates/sf-video/src/move_effects/power.rs:28`
- [ ] Drive Impact swing effect — `crates/sf-video/src/move_effects/drive-impact-swing.png`, `crates/sf-video/src/move_effects/power.rs:30`
- [ ] Drive Rush accent effect — `crates/sf-video/src/move_effects/drive-rush.png`, `crates/sf-video/src/move_effects/power.rs:32`
- [ ] Focus ink effect — `crates/sf-video/src/move_effects/focus-ink.png`, `crates/sf-video/src/move_effects/power.rs:34`
- [ ] Geki's shuriken effect — `crates/sf-video/src/move_effects/geki-shuriken.png`, `crates/sf-video/src/move_effects/bonus.rs:10`
- [ ] Geki's shuriken hit effect — `crates/sf-video/src/move_effects/geki-shuriken-hit.png`, `crates/sf-video/src/move_effects/bonus.rs:12`
- [ ] Geki's vanish effect — `crates/sf-video/src/move_effects/geki-vanish.png`, `crates/sf-video/src/move_effects/bonus.rs:14`
- [ ] Evil Ryu's Satsui glide effect — `crates/sf-video/src/move_effects/satsui-glide.png`, `crates/sf-video/src/move_effects/bonus.rs:16`
- [ ] Psycho Crusher flame (also turned upside down) effect — `crates/sf-video/src/move_effects/bison-crusher.png`, `crates/sf-video/src/move_effects/bonus.rs:20`
- [ ] Satsui hit effect — `crates/sf-video/src/move_effects/satsui-hit.png`, `crates/sf-video/src/move_effects/bonus.rs:22`
- [ ] Birdie rush effect — `crates/sf-video/src/move_effects/roster/birdie-rush.png`, `crates/sf-video/src/move_effects/roster.rs:11`
- [ ] Birdie super effect — `crates/sf-video/src/move_effects/roster/birdie-super.png`, `crates/sf-video/src/move_effects/roster.rs:13`
- [ ] Birdie's donut effect — `crates/sf-video/src/move_effects/roster/birdie-donut.png`, `crates/sf-video/src/move_effects/roster.rs:19`
- [ ] Birdie's bitten donut effect — `crates/sf-video/src/move_effects/roster/birdie-donut-bitten.png`, `crates/sf-video/src/move_effects/roster.rs:20`
- [ ] Birdie's can effect — `crates/sf-video/src/move_effects/roster/birdie-can.png`, `crates/sf-video/src/move_effects/roster.rs:21`
- [ ] Birdie's tipped can effect — `crates/sf-video/src/move_effects/roster/birdie-can-tipped.png`, `crates/sf-video/src/move_effects/roster.rs:22`
- [ ] Birdie's banana effect — `crates/sf-video/src/move_effects/roster/birdie-banana.png`, `crates/sf-video/src/move_effects/roster.rs:23`
- [ ] Birdie's peeled banana effect — `crates/sf-video/src/move_effects/roster/birdie-banana-peeled.png`, `crates/sf-video/src/move_effects/roster.rs:24`
- [ ] Banana peel on the floor effect — `crates/sf-video/src/move_effects/roster/birdie-floor-peel.png`, `crates/sf-video/src/move_effects/roster.rs:33`
- [ ] Can rolling on the floor effect — `crates/sf-video/src/move_effects/roster/birdie-floor-can.png`, `crates/sf-video/src/move_effects/roster.rs:34`
- [ ] Eagle strike effect — `crates/sf-video/src/move_effects/roster/eagle-strike.png`, `crates/sf-video/src/move_effects/roster.rs:38`
- [ ] Eagle super effect — `crates/sf-video/src/move_effects/roster/eagle-super.png`, `crates/sf-video/src/move_effects/roster.rs:40`
- [ ] Retsu kick effect — `crates/sf-video/src/move_effects/roster/retsu-kick.png`, `crates/sf-video/src/move_effects/roster.rs:42`
- [ ] Retsu kiai effect — `crates/sf-video/src/move_effects/roster/retsu-kiai.png`, `crates/sf-video/src/move_effects/roster.rs:44`
- [ ] Lee palm effect — `crates/sf-video/src/move_effects/roster/lee-palm.png`, `crates/sf-video/src/move_effects/roster.rs:46`
- [ ] Mike punch effect — `crates/sf-video/src/move_effects/roster/mike-punch.png`, `crates/sf-video/src/move_effects/roster.rs:48`
- [ ] Joe kick effect — `crates/sf-video/src/move_effects/roster/joe-kick.png`, `crates/sf-video/src/move_effects/roster.rs:50`
- [ ] Drawn-in-code kick trail `JaguarKick` — `crates/sf-video/src/move_effects/kicks.rs:111` (`JaguarKick`)
- [ ] Drawn-in-code kick trail `JaguarRevolver` — `crates/sf-video/src/move_effects/kicks.rs:116` (`JaguarRevolver`)
- [ ] Drawn-in-code kick trail `JaguarRise` — `crates/sf-video/src/move_effects/kicks.rs:122` (`JaguarRise`)
- [ ] Drawn-in-code kick trail `ShippuKick` — `crates/sf-video/src/move_effects/kicks.rs:128` (`ShippuKick`)
- [ ] Drawn-in-code kick trail `ShippuSpiral` — `crates/sf-video/src/move_effects/kicks.rs:134` (`ShippuSpiral`)
- [ ] Drawn-in-code kick trail `DragonlashFlame` — `crates/sf-video/src/move_effects/kicks.rs:145` (`DragonlashFlame`)
- [ ] Drawn-in-code kick trail `GurenSweep` — `crates/sf-video/src/move_effects/kicks.rs:151` (`GurenSweep`)
- [ ] Drawn-in-code kick trail `Shinryuken` — `crates/sf-video/src/move_effects/kicks.rs:187` (`Shinryuken`)

### Music: 1987 tunes (played from the player's ROM)

- [ ] Tune 0x28: Retsu's stage theme — `crates/sf-engine/src/theme.rs:36` (`ThemeId::Retsu`)
- [ ] Tune 0x29: Geki's stage theme — `crates/sf-engine/src/theme.rs:37` (`ThemeId::Geki`)
- [ ] Tune 0x2a: Joe's stage theme — `crates/sf-engine/src/theme.rs:38` (`ThemeId::Joe`)
- [ ] Tune 0x2b: Mike's stage theme — `crates/sf-engine/src/theme.rs:39` (`ThemeId::Mike`)
- [ ] Tune 0x2c: Birdie's stage theme — `crates/sf-engine/src/theme.rs:40` (`ThemeId::Birdie`)
- [ ] Tune 0x2d: Eagle's stage theme — `crates/sf-engine/src/theme.rs:41` (`ThemeId::Eagle`)
- [ ] Tune 0x2e: Lee's stage theme — `crates/sf-engine/src/theme.rs:42` (`ThemeId::Lee`)
- [ ] Tune 0x2f: Gen's stage theme — `crates/sf-engine/src/theme.rs:43` (`ThemeId::Gen`)
- [ ] Tune 0x30: Adon's stage theme — `crates/sf-engine/src/theme.rs:44` (`ThemeId::Adon`)
- [ ] Tune 0x31: Sagat's stage theme — `crates/sf-engine/src/theme.rs:45` (`ThemeId::Sagat`)
- [ ] Tune 0x32: Ending music — `crates/sf-engine/src/tasks.rs:5901` (`queue_sound`)
- [ ] Tune 0x33: Opponent intro / VS screen tune — `crates/sf-engine/src/tasks.rs:7586` (`queue_sound`)
- [ ] Tune 0x36: Staff roll music — `crates/sf-engine/src/tasks.rs:4048` (`queue_sound`)
- [ ] Tune 0x37: Match-win jingle — `crates/sf-engine/src/tasks.rs:5259` (`queue_sound`)
- [ ] Tune 0x38: Name entry music — `crates/sf-engine/src/tasks.rs:5382` (`queue_sound`)
- [ ] Tune 0x39: Ranking screen music — `crates/sf-engine/src/tasks.rs:4592` (`queue_sound`)
- [ ] Tune 0x3a: Power-and-timing bonus stage tune — `crates/sf-engine/src/tasks.rs:3772` (`queue_sound`)
- [ ] Tune 0x3b: Break-the-objects bonus stage tune — `crates/sf-engine/src/tasks.rs:3878` (`queue_sound`)
- [ ] Tune 0x3c: Continue screen tune — `crates/sf-engine/src/tasks.rs:4330` (`queue_sound`)
- [ ] Tune 0x3e: A New Challenger fanfare — `crates/sf-engine/src/tasks.rs:7642` (`queue_sound`)
- [ ] Tune 0x34: country select music (also used by the World Tour fighter select) — `crates/sf-engine/src/front/mod.rs:101` (`COUNTRY_SELECT`)
- [ ] Main menu music choice POWER AND TIMING (default) — `crates/sf-engine/src/jukebox.rs:136` (`MENU_TRACKS`)
- [ ] Main menu music choice BREAK THE OBJECTS — `crates/sf-engine/src/jukebox.rs:137` (`MENU_TRACKS`)
- [ ] Main menu music choice BOTH, ALTERNATING — `crates/sf-engine/src/jukebox.rs:138` (`MENU_TRACKS`)

### Music: added scores (FM, SF1 sound driver)

- *(information, not held: ruling 2, developer only)* Test theme (command 0x40), an original piece, used by the test stage (developer) — `art/themes/test-theme.score:7` (`title`)
- [ ] Abigail's theme (command 0x5d): Abigail - Final Fight Bay Area 3 (SF1 instruments); listed as a theme of stage name `belger` — `assets/sf1-port-music/abigail.score:3` (`command`), `crates/sf-engine/src/theme.rs:75`
- [ ] Akuma's theme (command 0x56): Akuma - Alpha 2 (SF1 instruments); listed as a theme of stage name `gouken` — `assets/sf1-port-music/akuma.score:3` (`command`), `crates/sf-engine/src/theme.rs:68`
- [ ] Balrog's theme (command 0x54): Balrog (boxer) - World Warrior (SF1 instruments); listed as a theme of stage name `vega` — `assets/sf1-port-music/balrog.score:3` (`command`), `crates/sf-engine/src/theme.rs:66`
- [ ] Belger's theme (command 0x4c): Belger - Final Fight Revenge ST-V full arrangement; listed as a theme of stage name `belger` — `assets/sf1-port-music/belger.score:2` (`command`), `crates/sf-engine/src/theme.rs:58`
- [ ] Bison's theme (command 0x42): M. Bison (dictator) - World Warrior (SF1 instruments); listed as a theme of stage name `bison` — `assets/sf1-port-music/bison.score:3` (`command`), `crates/sf-engine/src/theme.rs:48`
- [ ] Charlie's theme (command 0x57): Charlie Nash - Alpha 2 (SF1 instruments); listed as a theme of stage name `rose` — `assets/sf1-port-music/charlie.score:3` (`command`), `crates/sf-engine/src/theme.rs:69`
- [ ] Chun Li's theme (command 0x53): Chun-Li - World Warrior (SF1 instruments); listed as a theme of stage name `dorai` — `assets/sf1-port-music/chun-li.score:3` (`command`), `crates/sf-engine/src/theme.rs:65`
- [ ] Cody's theme (command 0x5a): Cody - Final Fight Subway Park 1 (SF1 instruments); listed as a theme of stage name `damnd` — `assets/sf1-port-music/cody.score:3` (`command`), `crates/sf-engine/src/theme.rs:72`
- [ ] Damnd's theme (command 0x49): Damnd - Final Fight Revenge ST-V full arrangement; listed as a theme of stage name `damnd` — `assets/sf1-port-music/damnd.score:2` (`command`), `crates/sf-engine/src/theme.rs:55`
- [ ] Dan's theme (command 0x55): Dan - Alpha 2 (SF1 instruments); listed as a theme of stage name `gou-hibiki` — `assets/sf1-port-music/dan.score:3` (`command`), `crates/sf-engine/src/theme.rs:67`
- [ ] Dhalsim's theme (command 0x47): Dhalsim - World Warrior (SF1 instruments); listed as a theme of stage name `dhalsim` — `assets/sf1-port-music/dhalsim.score:3` (`command`), `crates/sf-engine/src/theme.rs:53`
- [ ] Dorai's theme (command 0x45): Dorai - Alpha 2 (SF1 instruments); listed as a theme of stage name `dorai` — `assets/sf1-port-music/dorai.score:3` (`command`), `crates/sf-engine/src/theme.rs:51`
- [ ] Evil Ryu's theme (command 0x51): Evil Ryu - Alpha 3 (SF1 instruments); listed as a theme of stage name `evil-ryu` — `assets/sf1-port-music/evil-ryu.score:3` (`command`), `crates/sf-engine/src/theme.rs:63`
- [ ] Gou Hibiki's theme (command 0x44): Gou Hibiki - Alpha 3 (SF1 instruments and drums); listed as a theme of stage name `gou-hibiki` — `assets/sf1-port-music/gou-hibiki.score:3` (`command`), `crates/sf-engine/src/theme.rs:50`
- [ ] Gouken's theme (command 0x43): Gouken - Alpha 3 (SF1 instruments); listed as a theme of stage name `gouken` — `assets/sf1-port-music/gouken.score:3` (`command`), `crates/sf-engine/src/theme.rs:49`
- [ ] Goutetsu's theme (command 0x58): Goutetsu - Alpha 3 (SF1 instruments); listed as a theme of stage name `gouken` — `assets/sf1-port-music/goutetsu.score:3` (`command`), `crates/sf-engine/src/theme.rs:70`
- [ ] Guile's theme (command 0x46): Guile - World Warrior (SF1 instruments); listed as a theme of stage name `guile` — `assets/sf1-port-music/guile.score:3` (`command`), `crates/sf-engine/src/theme.rs:52`
- [ ] Guy's theme (command 0x59): Guy - Slum 1 (SF1 instruments); listed as a theme of stage name `damnd` — `assets/sf1-port-music/guy.score:3` (`command`), `crates/sf-engine/src/theme.rs:71`
- [ ] Haggar's theme (command 0x4a): Haggar - Final Fight Slum 2 (SF1 instruments); listed as a theme of stage name `haggar` — `assets/sf1-port-music/haggar.score:3` (`command`), `crates/sf-engine/src/theme.rs:56`
- [ ] Hugo's theme (command 0x5c): Hugo - Final Fight West Side 1 (SF1 instruments); listed as a theme of stage name `haggar` — `assets/sf1-port-music/hugo.score:3` (`command`), `crates/sf-engine/src/theme.rs:74`
- [ ] Ken's theme (command 0x52): Ken - World Warrior (SF1 instruments) — `assets/sf1-port-music/ken.score:3` (`command`), `crates/sf-engine/src/theme.rs:64`
- [ ] Oro's theme (command 0x48): Oro - 2nd Impact arcade normal stage (SF1 instruments); listed as a theme of stage name `oro` — `assets/sf1-port-music/oro.score:3` (`command`), `crates/sf-engine/src/theme.rs:54`
- [ ] Poison's theme (command 0x5e): Poison - Final Fight Bay Area 1 (SF1 instruments); listed as a theme of stage name `haggar` — `assets/sf1-port-music/poison.score:3` (`command`), `crates/sf-engine/src/theme.rs:76`
- [ ] Rolento's theme (command 0x5b): Rolento - Final Fight Industrial Area 2 (SF1 instruments); listed as a theme of stage name `sodom` — `assets/sf1-port-music/rolento.score:3` (`command`), `crates/sf-engine/src/theme.rs:73`
- [ ] Rose's theme (command 0x4e): Rose - Alpha 2 (SF1 instruments); listed as a theme of stage name `rose` — `assets/sf1-port-music/rose.score:3` (`command`), `crates/sf-engine/src/theme.rs:60`
- [ ] Ryu's theme, also played in Arcade when Ryu is the CPU opponent (command 0x41): Ryu - World Warrior (SF1 instruments) — `assets/sf1-port-music/ryu.score:6` (`command`), `crates/sf-engine/src/theme.rs:47`
- [ ] Sodom's theme (command 0x4b): Sodom - Final Fight Subway Park 2 (SF1 instruments); listed as a theme of stage name `sodom` — `assets/sf1-port-music/sodom.score:3` (`command`), `crates/sf-engine/src/theme.rs:57`
- [ ] Vega's theme (command 0x50): Vega (claw) - World Warrior (SF1 instruments); listed as a theme of stage name `vega` — `assets/sf1-port-music/vega.score:3` (`command`), `crates/sf-engine/src/theme.rs:62`
- [ ] Zangief's theme (command 0x4f): Zangief - World Warrior (SF1 instruments); listed as a theme of stage name `zangief` — `assets/sf1-port-music/zangief.score:3` (`command`), `crates/sf-engine/src/theme.rs:61`
- [ ] Zeku's theme (command 0x4d): Zeku - Alpha 3 (SF1 instruments); listed as a theme of stage name `zeku` — `assets/sf1-port-music/zeku.score:3` (`command`), `crates/sf-engine/src/theme.rs:59`
- [ ] Title screen theme slot (command 0x7e): the code asks the music pack for it, but no committed score provides it — `crates/sf-engine/src/front/mod.rs:103` (`TITLE_THEME`)
- [ ] Stages sharing several character themes rotate or pick by who is fighting — `crates/sf-engine/src/front/session/theme_selection.rs:46` (`ThemeRotation::choose`)
- [ ] Fallback: a stage whose added score is missing plays 1987 tune 0x29 — `crates/sf-video/src/background_bank.rs:149` (`FALLBACK_THEME`)

### Jukebox and local packs (player's own audio)

- [ ] Local music pack `sf1-port-music` beside the ROMs overrides the bundled scores — `crates/sf-host/src/themes.rs:50` (`load_with_fallbacks`)
- [ ] Jukebox custom tracks from a `jukebox` folder: per fighter, per stage, global, or NATIVE — `crates/sf-engine/src/jukebox.rs:403` (`Jukebox::resolve`)
- [ ] Jukebox audio formats OGG, WAV, FLAC — `crates/sf-engine/src/jukebox.rs:61` (`TRACK_EXTENSIONS`)
- [ ] Jukebox tracker modules (MOD, XM, S3M, IT and the rest libopenmpt reads) — `crates/sf-host/src/tracker.rs:46` (`is_tracker_extension`)
- [ ] Jukebox loop points: LOOPSTART/LOOPLENGTH tags, WAV `smpl` loop — `crates/sf-host/src/track.rs:51` (`LOOP_START_TAG`)

### Sound effects

- [ ] 1987 FM effect set, commands 0x00-0x27 (effects and stop commands; grouped), from the ROM — `crates/sf-engine/src/session_io.rs:331` (`sound_test_catalog`)
- [ ] Menu cursor sound (effect 0x09) — `crates/sf-engine/src/front/mod.rs:98` (`CURSOR`)
- [ ] Menu confirm sound (effect 0x0f) — `crates/sf-engine/src/front/mod.rs:99` (`CONFIRM`)
- [ ] 1987 sampled hits, voices and shouts, commands 0x81-0xbf on two MSM5205 chips (grouped), from the ROM — `crates/sf-engine/src/session_io.rs:337` (`sound_test_catalog`)
- [ ] Added synthesised impact accent: Heavy strike — `crates/sf-audio/src/impact.rs:37` (`ImpactAccent::HeavyStrike`)
- [ ] Added synthesised impact accent: Mat slam — `crates/sf-audio/src/impact.rs:42` (`ImpactAccent::MatSlam`)
- [ ] Added synthesised impact accent: Wall slam — `crates/sf-audio/src/impact.rs:47` (`ImpactAccent::WallSlam`)
- [ ] (?) Service-style sound test list (FM, music, samples); I found it used only by a test, not by a screen — `crates/sf-engine/src/session_io.rs:361` (`SoundTest::open`)

### Announcer

- [ ] ANNOUNCER VOICE Ringside (default), the bundled 22-line pack — `crates/sf-video/src/announcer.rs:19` (`AnnouncerVoice::Ringside`)
- [ ] ANNOUNCER VOICE Japanese: optional local 35-line pack in `sf1-port-voice/japanese`; none is committed — `crates/sf-video/src/announcer.rs:20` (`AnnouncerVoice::Japanese`)
- [ ] Ringside line "Super" — `assets/sf1-port-voice/super.vox`, `assets/sf1-port-voice/manifest.json:89`
- [ ] Ringside line "Perfect" — `assets/sf1-port-voice/perfect.vox`, `assets/sf1-port-voice/manifest.json:73`
- [ ] Ringside line "Perfect Parry" — `assets/sf1-port-voice/perfect_parry.vox`, `assets/sf1-port-voice/manifest.json:77`
- [ ] Ringside line "Counter" — `assets/sf1-port-voice/counter.vox`, `assets/sf1-port-voice/manifest.json:57`
- [ ] Ringside line "Punish Counter" — `assets/sf1-port-voice/punish_counter.vox`, `assets/sf1-port-voice/manifest.json:81`
- [ ] Ringside line "Crush Counter" — `assets/sf1-port-voice/crush_counter.vox`, `assets/sf1-port-voice/manifest.json:61`
- [ ] Ringside line "Alpha Counter" — `assets/sf1-port-voice/alpha_counter.vox`, `assets/sf1-port-voice/manifest.json:5`
- [ ] Ringside line "Reversal" — `assets/sf1-port-voice/reversal.vox`, `assets/sf1-port-voice/manifest.json:85`
- [ ] Ringside line "First Attack" — `assets/sf1-port-voice/first_attack.vox`, `assets/sf1-port-voice/manifest.json:69`
- [ ] Ringside line "Burnout" — `assets/sf1-port-voice/burnout.vox`, `assets/sf1-port-voice/manifest.json:9`
- [ ] Ringside line "Custom Combo" — `assets/sf1-port-voice/custom_combo.vox`, `assets/sf1-port-voice/manifest.json:65`
- [ ] Ringside line "5 hit combo" — `assets/sf1-port-voice/combo_5.vox`, `assets/sf1-port-voice/manifest.json:37`
- [ ] Ringside line "6 hit combo" — `assets/sf1-port-voice/combo_6.vox`, `assets/sf1-port-voice/manifest.json:41`
- [ ] Ringside line "7 hit combo" — `assets/sf1-port-voice/combo_7.vox`, `assets/sf1-port-voice/manifest.json:45`
- [ ] Ringside line "8 hit combo" — `assets/sf1-port-voice/combo_8.vox`, `assets/sf1-port-voice/manifest.json:49`
- [ ] Ringside line "9 hit combo" — `assets/sf1-port-voice/combo_9.vox`, `assets/sf1-port-voice/manifest.json:53`
- [ ] Ringside line "10 hit combo" — `assets/sf1-port-voice/combo_10.vox`, `assets/sf1-port-voice/manifest.json:13`
- [ ] Ringside line "11 hit combo" — `assets/sf1-port-voice/combo_11.vox`, `assets/sf1-port-voice/manifest.json:17`
- [ ] Ringside line "12 hit combo" — `assets/sf1-port-voice/combo_12.vox`, `assets/sf1-port-voice/manifest.json:21`
- [ ] Ringside line "13 hit combo" — `assets/sf1-port-voice/combo_13.vox`, `assets/sf1-port-voice/manifest.json:25`
- [ ] Ringside line "14 hit combo" — `assets/sf1-port-voice/combo_14.vox`, `assets/sf1-port-voice/manifest.json:29`
- [ ] Ringside line "15 hit combo" — `assets/sf1-port-voice/combo_15.vox`, `assets/sf1-port-voice/manifest.json:33`
- [ ] 1987 announcer call "japan" (ROM sample 0x8f; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:88` (`CLASSIC`)
- [ ] 1987 announcer call "usa" (ROM sample 0x90; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:89` (`CLASSIC`)
- [ ] 1987 announcer call "england" (ROM sample 0x91; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:90` (`CLASSIC`)
- [ ] 1987 announcer call "china" (ROM sample 0x92; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:91` (`CLASSIC`)
- [ ] 1987 announcer call "thailand" (ROM sample 0x93; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:92` (`CLASSIC`)
- [ ] 1987 announcer call "fight" (ROM sample 0x94; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:93` (`CLASSIC`)
- [ ] 1987 announcer call "game over" (ROM sample 0x95; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:94` (`CLASSIC`)
- [ ] 1987 announcer call "time up" (ROM sample 0x96; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:95` (`CLASSIC`)
- [ ] 1987 announcer call "round 1" (ROM sample 0x97; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:96` (`CLASSIC`)
- [ ] 1987 announcer call "round 2" (ROM sample 0x98; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:97` (`CLASSIC`)
- [ ] 1987 announcer call "round 3" (ROM sample 0x99; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:98` (`CLASSIC`)
- [ ] 1987 announcer call "round 4" (ROM sample 0x9a; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:99` (`CLASSIC`)
- [ ] 1987 announcer call "round 5" (ROM sample 0x9b; with ANNOUNCER VOICE Japanese, a local Japanese line can replace it in overhaul fights) — `crates/sf-video/src/announcer.rs:100` (`CLASSIC`)
- [ ] Ringside Settings audition plays the ROM's FIGHT! — `crates/sf-audio/src/announcer.rs:160` (`add_rom_fight`)
- [ ] One line at a time: higher priority cuts in, a waiting line is dropped after half a second — `crates/sf-audio/src/announcer.rs:58` (`WAIT_FRAMES`)

### Sound options (keys are the settings section's)

- [ ] MASTER volume 0-10 — `crates/sf-engine/src/front/settings.rs:1247` (`Row`)
- [ ] ANNOUNCER volume 0-10 (0 is off) — `crates/sf-engine/src/front/settings.rs:1248` (`Row`)
- [ ] ANNOUNCER VOICE — `crates/sf-engine/src/front/settings.rs:1249` (`Row`)
- [ ] FM volume 0-10 — `crates/sf-engine/src/front/settings.rs:1250` (`Row`)
- [ ] SAMPLES volume 0-10 — `crates/sf-engine/src/front/settings.rs:1251` (`Row`)

### Questions raised here

- `crates/sf-engine/src/theme.rs:126` (`stage_members`) names 16 stages beyond the ten and the test stage (evil-ryu, bison, gouken, gou-hibiki, dorai, guile, dhalsim, oro, damnd, haggar, sodom, belger, zeku, rose, zangief, vega), but I found no stage records for them. Not listed as stages; do they count?
- The music pack has no title theme (command 0x7e), though the code plays one if present (`crates/sf-host/src/themes.rs`). Is its absence intended at the freeze, or is content missing from the repository?
- No Japanese announcer pack is committed (only `tools/voice/japanese.json` and related tooling). Should the inventory count its 35 lines as content? I listed only the option.
- The bonus challenger data names stages (Japan Temple Night, Dojo, Thailand Shrine, Metro City Alley, Wrestling Ring, US Harbor, Shadaloo Temple, China Courtyard) and costumes (Tengu, Prison, Mayor, Stitched, Qipao, Master) in `crates/sf-engine/src/bonus.rs`, but I found no art for them and no non-test caller. I did not list them as stages or palettes; do they count?
- `crates/sf-engine/src/bonus_arcade.rs` generates placeholder ending panels (`ending_panels`, line 223), with bonus names Plank, Barrels, Drums and Glass; I found no caller outside tests. Not listed.
- Era costume and palette-number choices can be selected (and are carried in replays), but I found no drawing code that reads them. Are they content to keep?
- `RELEASED_WAVES` is 0 (`crates/sf-video/src/background_bank.rs`), so no challenger stage exists to list.
- `assets/sf1-port-art/candidates/`, `assets/sf1-port-voice/archive/`, `art/generations/`, `art/pending-kage/`, `art/pending-review/` and `tools/key_art/` are pipeline material that I treated as not game content. Confirm, or say if they need their own lines.
- The vendored shader presets with no built-in look (Guest fast/fastest, Royale fast, crt-geom) are shipped beside the exe but are not in the CRT LOOK list; covered only by the single shader-set line.
- `art/review/*-palette.json` records approvals of the mirror palettes; I treated these as process records, not content.
- `bison-psycho-blast.png` is a stand-in cut from the Inferno art (`crates/sf-video/src/move_effects/README.md:21`). Should it be marked as a placeholder?
- Kage's 71 redrawn ROM poses are grouped on one line. Say if each needs its own line.
- The FM effects and sampled sounds are grouped as two sets, not one line per command. Say if each command needs a line.

## Settings and files

### The player's folder

- [ ] Windows player folder: %APPDATA%\sf1-port — `crates/sf-engine/src/user_folder.rs:57` (`Platform::Windows`)
- [ ] Linux/Unix player folder: $XDG_DATA_HOME/sf1-port (absolute paths only), else ~/.local/share/sf1-port — `crates/sf-engine/src/user_folder.rs:60` (`XDG_DATA_HOME, HOME`)
- [ ] Under RecompLauncher the player folder is exactly the folder RECOMPLAUNCHER_DATA names (no sf1-port subfolder) — `crates/sf-engine/src/user_folder.rs:53` (`LAUNCHER_DATA`)
- [ ] With none of those variables set, the folder is sf1-port in the working folder — `crates/sf-engine/src/user_folder.rs:63` (`FOLDER`)
- *(information, not held: ruling 2, developer only)* Each Evil Ryu / Kage playtest flag uses its own subfolder for settings, saves and log: evil-ryu-spike, evil-ryu-alpha2, evil-ryu-alpha3-a, evil-ryu-alpha3-v, evil-ryu-alpha3-x, evil-ryu-ae2012, evil-ryu-ae2012-ultra2, evil-ryu-usf4, kage-sfv, kage-sfv-ii, evil-ryu-sf6 (developer) — `crates/sf-game/src/main.rs:196` (`app_dir`)

### Files the game writes

- [ ] settings.toml in the player folder: video, sound, netplay, device and menu settings, Jukebox picks — `crates/sf-host/src/files.rs:25` (`settings_path`)
- [ ] match_config.toml: ruleset preset, gameplay toggles, roster, control schemes, difficulty, round time, CPU styles — `crates/sf-host/src/files.rs:41` (`match_config_path`)
- [ ] bindings.toml: keyboard and pad bindings — `crates/sf-host/src/files.rs:45` (`bindings_path`)
- [ ] world_tour.toml: World Tour save (progress, XP, perks, loadout); written when the profile changes, atomically through a temp file — `crates/sf-game/src/main.rs:803` (`take_world_tour_changed`)
- [ ] First launch writes settings.toml, match_config.toml and bindings.toml with their defaults if missing — `crates/sf-host/src/files.rs:69` (`one`)
- [ ] A settings, match_config or bindings file that fails to parse is logged, copied to <name>.rejected, and its defaults used — `crates/sf-host/src/files.rs:87` (`.rejected`)
- [ ] A world_tour.toml that fails to parse is logged and a fresh profile used (no .rejected copy) — `crates/sf-host/src/files.rs:32` (`load_world_tour`)
- [ ] sf-game.log: overwritten at every launch; lines are seconds, kind, text (version, settings, roms, pads, parse, untranslated, art, stages, themes, voice and more); also printed to stderr — `crates/sf-host/src/log.rs:26` (`Log::create`)
- [ ] replays/replay-<id>.sf1replay: saved match replays; newest 20 kept, older ones deleted — `crates/sf-host/src/replays.rs:17` (`replay_name`)
- [ ] replays/.save.lock: lock file that serialises replay saving across game windows — `crates/sf-host/src/replays.rs:113` (`.save.lock`)
- [ ] replays/replay-<pid>-<n>.tmp: temporary file a replay is written to before rename — `crates/sf-host/src/replays.rs:123` (`temp_path`)
- [ ] shaders/saved/<NAME>.slangp: CRT looks saved from the tuning screen's SAVE AS (written via <NAME>.part) — `crates/sf-host/src/shaders.rs:254` (`save_look`)
- [ ] sf1-port-looks-<pid>-<n> folders in the system temp folder: resolved copy of a saved look while it loads; leftovers over an hour old are swept at launch — `crates/sf-host/src/shaders.rs:310` (`loadable`)

### Files and folders the game reads that a player can supply

- [ ] shaders/**/*.slangp under the player folder (up to 6 folders deep, not saved/): drop-in CRT looks listed in CRT LOOK — `crates/sf-host/src/shaders.rs:118` (`find_drop_ins`)
- [ ] shaders folder beside the executable: the built-in looks' presets (looks/*.slangp) — `crates/sf-host/src/shaders.rs:89` (`shaders_dir`)
- [ ] jukebox/ folder beside each ROM folder: the player's OGG, WAV, FLAC and tracker-module tracks (absolute paths in settings also work) — `crates/sf-host/src/jukebox.rs:39` (`FOLDER`)
- [ ] sf1-port-art/ pack beside the ROM folders, else assets/ beside the executable or in the working folder — `crates/sf-host/src/art.rs:57` (`pack_folders`)
- [ ] sf1-port-voice/ announcer pack (Ringside), and its japanese/ subfolder (Japanese), beside the ROMs, else under assets/ — `crates/sf-host/src/voice.rs:68` (`VoicePacks::load`)
- [ ] sf1-port-music/*.score pack beside the ROM folders, with missing character scores filled from assets/sf1-port-music — `crates/sf-host/src/themes.rs:50` (`load_with_fallbacks`)
- [ ] Art pack manifest.json keys: format (1), files{name: {size, crc32}}; unknown keys refused — `crates/sf-video/src/art_pack.rs:37` (`Manifest`)
- [ ] Voice pack manifest.json keys: format, sample_rate, lines{stem: {nibbles, crc32}}, with one <stem>.vox per line — `crates/sf-audio/src/announcer.rs:106` (`VoiceStore::open`)

### settings.toml keys (unknown key or bad value rejects the whole file, except Jukebox tables)

- [ ] scale: windowed scale, 1-20 (0 reads as 1), default 3 — `crates/sf-engine/src/front/settings.rs:640` (`scale`)
- [ ] fullscreen: true/false, default true (borderless fullscreen) — `crates/sf-engine/src/front/settings.rs:644` (`fullscreen`)
- [ ] vsync: true/false, default true — `crates/sf-engine/src/front/settings.rs:644` (`vsync`)
- [ ] screen_shake: true/false, default true; shake on mat and wall impacts — `crates/sf-engine/src/front/settings.rs:644` (`screen_shake`)
- [ ] frame_delay_ms: 0-4, default 0; larger values are clamped, not refused; a CRT look caps the delay used at 0 — `crates/sf-engine/src/front/settings.rs:643` (`frame_delay_ms`)
- [ ] gauge_art: "ruled" (default), "blocks", "plate"; era gauge drawing style — `crates/sf-engine/src/front/settings.rs:659` (`gauge_art`)
- [ ] gauge_layout: "classic" (default), "compact"; era gauge size and position — `crates/sf-engine/src/front/settings.rs:665` (`gauge_layout`)
- [ ] aspect: "true_4_3" (default), "integer_4_3", "square", "fill" — `crates/sf-engine/src/front/settings.rs:671` (`aspect`)
- [ ] master: volume 0-10, default 10 — `crates/sf-engine/src/front/settings.rs:683` (`master`)
- [ ] fm: FM volume 0-10, default 10 — `crates/sf-engine/src/front/settings.rs:684` (`fm`)
- [ ] samples: sample volume 0-10, default 10 — `crates/sf-engine/src/front/settings.rs:685` (`samples`)
- [ ] announcer: announcer volume 0-10, default 10 (0 is off) — `crates/sf-engine/src/front/settings.rs:686` (`announcer`)
- [ ] announcer_voice: "ringside" or "japanese"; default "ringside" — `crates/sf-engine/src/front/settings.rs:687` (`announcer_voice`)
- [ ] rom_folder: quoted ROM folder or archive tried after the standard places; "" (default) is unset; written when the player browses to a set — `crates/sf-engine/src/front/settings.rs:737` (`rom_folder`)
- [ ] cabinet_dsw1: 1987 cabinet DIP word, hex or decimal, default 0xdfff (no menu row) — `crates/sf-engine/src/front/settings.rs:746` (`cabinet_dsw1`)
- [ ] cabinet_dsw2: DIP word, default 0xffff (no menu row) — `crates/sf-engine/src/front/settings.rs:747` (`cabinet_dsw2`)
- [ ] p1_device: "auto" (default), "keyboard", "pad1", "pad2" — `crates/sf-engine/src/front/settings.rs:752` (`p1_device`)
- [ ] p2_device: "auto" (default), "keyboard", "pad1", "pad2" — `crates/sf-engine/src/front/settings.rs:752` (`p2_device`)
- [ ] hold_combo: true/false, default false; Training keeps the last combo count on screen — `crates/sf-engine/src/front/settings.rs:654` (`hold_combo`)
- [ ] fill_meters: true/false, default false; Training holds era meters full — `crates/sf-engine/src/front/settings.rs:656` (`fill_meters`)
- [ ] move_inputs: "arrows", "numpad" or "words"; how the move list writes inputs, default "arrows" — `crates/sf-engine/src/front/settings.rs:677` (`move_inputs`)
- [ ] crt_look: "off", a built-in look id, or a saved/drop-in id; default "arcade_cabinet"; unknown ids fall back to the default — `crates/sf-engine/src/front/settings.rs:741` (`crt_look`)
- [ ] player_tag: 1-12 of A-Z, 0-9, space, - and _; default "PLAYER" — `crates/sf-engine/src/front/settings.rs:693` (`player_tag`)
- [ ] netplay_input_delay: "auto" (default) or 0-4 frames — `crates/sf-engine/src/front/settings.rs:698` (`netplay_input_delay`)
- [ ] netplay_max_rollback: 1-8 frames, default 8 — `crates/sf-engine/src/front/settings.rs:705` (`netplay_max_rollback`)
- [ ] wired_only: true/false, default false; hides Wi-Fi rooms and refuses Wi-Fi challengers — `crates/sf-engine/src/front/settings.rs:655` (`wired_only`)
- [ ] netplay_hud: "compact" (default), "full", "off" — `crates/sf-engine/src/front/settings.rs:712` (`netplay_hud`)
- [ ] netplay_port: UDP port 1024-65535, default 7000 — `crates/sf-engine/src/front/settings.rs:720` (`netplay_port`)
- [ ] lobby_url: optional community room directory HTTP(S) URL, "" (default) is none (no Settings row) — `crates/sf-engine/src/front/settings.rs:727` (`lobby_url`)
- [ ] relay: custom Internet relay host or host:port, "" (default) uses relay.almamoto.com (port 7443) — `crates/sf-engine/src/front/settings.rs:732` (`relay`)
- [ ] main_menu: remembered cursor row, 0-7, default 0 — `crates/sf-engine/src/front/settings.rs:325` (`main_menu`)
- [ ] single_player_menu: remembered cursor row, 0-7, default 0 — `crates/sf-engine/src/front/settings.rs:325` (`single_player_menu`)
- [ ] multi_player_menu: remembered cursor row, 0-7, default 0 — `crates/sf-engine/src/front/settings.rs:325` (`multi_player_menu`)
- [ ] training_menu: remembered cursor row, 0-7, default 0 — `crates/sf-engine/src/front/settings.rs:325` (`training_menu`)
- [ ] Migration: frame_delay_ms above the current cap is clamped; a pre-escaping rom_folder with trailing backslash still reads; missing keys take defaults — `crates/sf-engine/src/front/settings.rs:455` (`unquoted`)
- [ ] [jukebox] global: track file for every fight without a stage or fighter entry; default none — `crates/sf-engine/src/jukebox.rs:463` (`global`)
- [ ] [jukebox] menu: main-menu tune, "power-timing" (default), "break-objects", "alternate" (only written when not the default) — `crates/sf-engine/src/jukebox.rs:455` (`menu`)
- [ ] [jukebox.stages] <stage name> = file or "NATIVE"; case-insensitive names — `crates/sf-engine/src/jukebox.rs:471` (`Section::Stages`)
- [ ] [jukebox.fighters] <fighter or challenger name> = file or "NATIVE"; beats the stage and global entries — `crates/sf-engine/src/jukebox.rs:473` (`Section::Fighters`)
- [ ] Bad Jukebox lines are skipped on load (rest of settings kept), with a .rejected copy; a key set twice: the later line wins — `crates/sf-engine/src/front/settings.rs:578` (`from_toml_lenient`)

### match_config.toml: top level and loading

- [ ] preset: "definitive_overhaul" (default), "faithful_1987", "classic_competitive", "pure_footsies_1987_plus", "custom" (display names also accepted); toggles that differ from the preset turn it into custom — `crates/sf-engine/src/config.rs:1544` (`preset`)
- [ ] Migration: preset names "sf1_plus_plus_competitive" and "SF1++ Competitive" load as Classic Competitive, and that file's ban list is reset to unrestricted — `crates/sf-engine/src/config.rs:1567` (`old_classic_name`)
- [ ] Migration: old keys symmetric_shotos_and_blockable_dp and balanced_damage_and_chip map to balanced_roster under Custom, ignored under named presets — `crates/sf-engine/src/config.rs:1607` (`LEGACY_REBALANCE_KEYS`)
- [ ] Migration: a Custom file that does not name true_combos, cancels or throws has each of them off — `crates/sf-engine/src/config.rs:1599` (`names_modern_rule`)
- [ ] Missing file or keys take the preset's values; unknown section, unknown or duplicate key, or bad value rejects the file — `crates/sf-engine/src/config.rs:1665` (`from_toml`)

### match_config.toml [toggles] (booleans accept true/1/on/yes and opposites; defaults below are Definitive Overhaul; all off under Faithful 1987)

- [ ] positive_edge_attacks (default true): attacks start on button press, not release — `crates/sf-engine/src/config.rs:1110` (`positive_edge_attacks`)
- [ ] negative_edge_specials (default true): specials also fire on release — `crates/sf-engine/src/config.rs:1111` (`negative_edge_specials`)
- [ ] recovery_input_buffer (default true): buffer inputs during stun and recovery — `crates/sf-engine/src/config.rs:1112` (`recovery_input_buffer`)
- [ ] recovery_buffer_window (0-30 frames, default 4) — `crates/sf-engine/src/config.rs:1113` (`recovery_buffer_window`)
- [ ] lenient_command_trackers (default true; false under Pure Footsies): easier special motions — `crates/sf-engine/src/config.rs:1124` (`lenient_command_trackers`)
- [ ] command_tracker_window (1-60 frames, default 28) — `crates/sf-engine/src/config.rs:1125` (`command_tracker_window`)
- [ ] command_release_grace (0-30 frames, default 8) — `crates/sf-engine/src/config.rs:1136` (`command_release_grace`)
- [ ] interruptible_walk_cycle (default true): actions interrupt walk frames — `crates/sf-engine/src/config.rs:1147` (`interruptible_walk_cycle`)
- [ ] anytime_jump_attacks (default true): jump attacks at any point of the jump — `crates/sf-engine/src/config.rs:1148` (`anytime_jump_attacks`)
- [ ] fast_prejump_crouch (default true): 4-frame instead of 9-frame jump startup — `crates/sf-engine/src/config.rs:1149` (`fast_prejump_crouch`)
- [ ] standard_high_low_block (default true): standard high/low blocking for both sides — `crates/sf-engine/src/config.rs:1150` (`standard_high_low_block`)
- [ ] balanced_roster (default true; false under Classic Competitive and Pure Footsies): roster rebalance numbers — `crates/sf-engine/src/config.rs:1151` (`balanced_roster`)
- [ ] true_combos (default true; false under Classic Competitive and Pure Footsies) — `crates/sf-engine/src/config.rs:1152` (`true_combos`)
- [ ] cancels (default true; false under Classic Competitive and Pure Footsies) — `crates/sf-engine/src/config.rs:1153` (`cancels`)
- [ ] throws (default true; false under Classic Competitive and Pure Footsies) — `crates/sf-engine/src/config.rs:1154` (`throws`)
- [ ] chip_death (default false): chip damage can KO — `crates/sf-engine/src/config.rs:1155` (`chip_death`)
- [ ] disable_fireball_slowdown (default true) — `crates/sf-engine/src/config.rs:1156` (`disable_fireball_slowdown`)
- [ ] real_second_timer_and_draws (default true): real-second timer and sudden-death decider — `crates/sf-engine/src/config.rs:1157` (`real_second_timer_and_draws`)
- [ ] fair_cpu_and_sagat_scaling (default true): CPU reaction delay, Retsu and Sagat/Adon fixes — `crates/sf-engine/src/config.rs:1160` (`fair_cpu_and_sagat_scaling`)
- [ ] cpu_reaction_delay (0-30 frames, default 8) — `crates/sf-engine/src/config.rs:1164` (`cpu_reaction_delay`)

### match_config.toml [roster]

- [ ] full_cast (default true; false under Faithful): 12-fighter select — `crates/sf-engine/src/config.rs:1198` (`full_cast`)
- [ ] four_country (default true; false under Faithful): four-country start — `crates/sf-engine/src/config.rs:1202` (`four_country`)
- [ ] what_if_styles (default true under Definitive only) — `crates/sf-engine/src/config.rs:1206` (`what_if_styles`)
- [ ] bonus_challengers (default true under Definitive only; Settings row greyed) — `crates/sf-engine/src/config.rs:1210` (`bonus_challengers`)
- [ ] secret_intrusions (default true under Definitive only; Settings row SECRET RIVALS greyed) — `crates/sf-engine/src/config.rs:1214` (`secret_intrusions`)
- [ ] ban: "unrestricted" (default), "standard_tournament", "low_tier_no_shoto" — `crates/sf-engine/src/config.rs:1218` (`ban`)
- [ ] mode: "arcade" (default), "versus", "training", "cpu" — `crates/sf-engine/src/config.rs:1219` (`mode`)
- [ ] p1: last Player 1 fighter name, default "Ryu" — `crates/sf-engine/src/config.rs:1220` (`p1`)
- [ ] p2: last Player 2 fighter name, default "Ken" — `crates/sf-engine/src/config.rs:1223` (`p2`)
- [ ] country: "Japan" (default), "USA", "China", "England" (also us, u.s.a., uk) — `crates/sf-engine/src/config.rs:1226` (`country`)

### match_config.toml [controls], [sf1plus], [era], [tour], [dips], [cpu]

- [ ] [controls] p1: "classic" (default), "pneumatic", "modern"; ignored under Faithful — `crates/sf-engine/src/config.rs:1247` (`p1`)
- [ ] [controls] p2: same values — `crates/sf-engine/src/config.rs:1250` (`p2`)
- [ ] [controls] modern_control_damage_penalty (default false; true under Classic Competitive): 20% less damage for Modern shortcuts — `crates/sf-engine/src/config.rs:1253` (`modern_control_damage_penalty`)
- [ ] [sf1plus] classic_1987_special_damage (default false; true under Faithful) — `crates/sf-engine/src/config.rs:1273` (`classic_1987_special_damage`)
- [ ] [sf1plus] disable_freeze_input_lockout (default true; false under Faithful) — `crates/sf-engine/src/config.rs:1274` (`disable_freeze_input_lockout`)
- [ ] [sf1plus] untechable_sf2_throws (default false) — `crates/sf-engine/src/config.rs:1275` (`untechable_sf2_throws`)
- [ ] [sf1plus] allow_corner_throw_loops (default false) — `crates/sf-engine/src/config.rs:1276` (`allow_corner_throw_loops`)
- [ ] [era] gauge: "era_default" (default; "no_gauges" under Pure Footsies), "no_gauges", "unified" — `crates/sf-engine/src/config.rs:1286` (`gauge`)
- [ ] [era] disable_comeback_scaling (default false): USF4 Ultra Double full damage — `crates/sf-engine/src/config.rs:1287` (`disable_comeback_scaling`)
- [ ] [era] disable_raw_drive_rush (default false) — `crates/sf-engine/src/config.rs:1294` (`disable_raw_drive_rush`)
- [ ] [tour] rpg (boolean, default false): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1314` (`rpg`)
- [ ] [tour] projectile_only (boolean, default false): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1315` (`projectile_only`)
- [ ] [tour] no_blocking (boolean, default false): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1318` (`no_blocking`)
- [ ] [tour] dramatic (boolean, default false): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1321` (`dramatic`)
- [ ] [tour] cross_era (boolean, default false): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1322` (`cross_era`)
- [ ] [tour] survival_waves (integer, default 0): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1323` (`survival_waves`)
- [ ] [tour] time_attack_frames (integer, default 0): legacy World Tour setting, kept for compatibility — `crates/sf-engine/src/config.rs:1326` (`time_attack_frames`)
- [ ] [dips] difficulty: 1-4 (Easy to Very Difficult), default 2 — `crates/sf-engine/src/config.rs:1638` (`difficulty`)
- [ ] [dips] round_time: 100, 150, 200 or 250, default 100 — `crates/sf-engine/src/config.rs:1639` (`round_time`)
- [ ] [cpu] p1_style: home (default), rushdown, zoning, footsies, turtle, grappler (menu row shows only with --stronger-cpu) — `crates/sf-engine/src/config.rs:1646` (`p1_style`)
- [ ] [cpu] p2_style: same values, default home — `crates/sf-engine/src/config.rs:1647` (`p2_style`)

### bindings.toml (a partial, duplicate or invalid file falls back wholly to defaults)

- [ ] p1_right: key, default Right — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_left: key, default Left — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_down: key, default Down — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_up: key, default Up — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button1: key, default A — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button2: key, default S — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button3: key, default D — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button4: key, default Z — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button5: key, default X — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p1_button6: key, default C — `crates/sf-host/src/bindings.rs:54` (`P1_KEYS`)
- [ ] p2_right: key, default H — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_left: key, default F — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_down: key, default G — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_up: key, default T — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button1: key, default U — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button2: key, default I — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button3: key, default O — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button4: key, default J — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button5: key, default K — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] p2_button6: key, default L — `crates/sf-host/src/bindings.rs:59` (`P2_KEYS`)
- [ ] coin1: cabinet switch key, default Key5 — `crates/sf-host/src/bindings.rs:94` (`coin1`)
- [ ] coin2: cabinet switch key, default Key6 — `crates/sf-host/src/bindings.rs:95` (`coin2`)
- [ ] start1: cabinet switch key, default Key1 — `crates/sf-host/src/bindings.rs:96` (`start1`)
- [ ] start2: cabinet switch key, default Key2 — `crates/sf-host/src/bindings.rs:97` (`start2`)
- [ ] service1: cabinet switch key, default Key9 — `crates/sf-host/src/bindings.rs:98` (`service1`)
- [ ] [menu] confirm: key, default Enter — `crates/sf-host/src/bindings.rs:115` (`confirm`)
- [ ] [menu] back: key, default Backspace — `crates/sf-host/src/bindings.rs:116` (`back`)
- [ ] [menu] start: key, default Space — `crates/sf-host/src/bindings.rs:117` (`start`)
- [ ] [menu] tab_left: key, default Q — `crates/sf-host/src/bindings.rs:118` (`tab_left`)
- [ ] [menu] tab_right: key, default E — `crates/sf-host/src/bindings.rs:119` (`tab_right`)
- [ ] [menu] filter: key, default Tab (may be "" for unbound) — `crates/sf-host/src/bindings.rs:120` (`filter`)
- [ ] [p1_pad] right: pad button, default DPAD RIGHT — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] left: pad button, default DPAD LEFT — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] down: pad button, default DPAD DOWN — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] up: pad button, default DPAD UP — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button1: pad button, default SQUARE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button2: pad button, default TRIANGLE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button3: pad button, default R1 — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button4: pad button, default CROSS — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button5: pad button, default CIRCLE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p1_pad] button6: pad button, default R2 — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] right: pad button, default DPAD RIGHT — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] left: pad button, default DPAD LEFT — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] down: pad button, default DPAD DOWN — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] up: pad button, default DPAD UP — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button1: pad button, default SQUARE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button2: pad button, default TRIANGLE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button3: pad button, default R1 — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button4: pad button, default CROSS — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button5: pad button, default CIRCLE — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [p2_pad] button6: pad button, default R2 — `crates/sf-host/src/bindings.rs:145` (`CLASSIC_PAD`)
- [ ] [menu_pad] confirm: default CROSS — `crates/sf-host/src/bindings.rs:174` (`DEFAULT_MENU_PAD`)
- [ ] [menu_pad] back: default CIRCLE — `crates/sf-host/src/bindings.rs:174` (`DEFAULT_MENU_PAD`)
- [ ] [menu_pad] start: default OPTIONS — `crates/sf-host/src/bindings.rs:174` (`DEFAULT_MENU_PAD`)
- [ ] [menu_pad] tab_left: default L1 — `crates/sf-host/src/bindings.rs:174` (`DEFAULT_MENU_PAD`)
- [ ] [menu_pad] tab_right: default R1 — `crates/sf-host/src/bindings.rs:174` (`DEFAULT_MENU_PAD`)
- [ ] [menu_pad] filter: default TRIANGLE, may be "" for unbound — `crates/sf-host/src/bindings.rs:177` (`DEFAULT_FILTER_PAD`)
- [ ] Allowed key names: Key0-Key9, A-Z, F1-F15, arrows, punctuation, editing and navigation keys, numpad, modifiers and Super keys — `crates/sf-host/src/bindings.rs:321` (`KEY_NAMES`)
- [ ] Allowed pad names: CROSS, CIRCLE, SQUARE, TRIANGLE, L1, R1, L2, R2, SHARE, OPTIONS, L3, R3, PS, DPAD RIGHT/LEFT/DOWN/UP — `crates/sf-host/src/pads.rs:60` (`PadButton::name`)
- [ ] Escape is fixed (quit/back) and refused as a binding — `crates/sf-host/src/bindings.rs:25` (`Key::Escape`)
- [ ] Migration: a file without [menu], [p1_pad], [p2_pad] or [menu_pad] takes their defaults — `crates/sf-host/src/bindings.rs:687` (`from_toml`)
- [ ] Migration: a file without a filter entry gets Tab/Triangle, or unbound where already taken — `crates/sf-host/src/bindings.rs:796` (`filter_key`)
- [ ] The 25 cabinet inputs may be written at top level or under [p1], [p2], [cabinet] (p1_/p2_ prefix optional there) — `crates/sf-host/src/bindings.rs:764` (`canonical_name`)

### world_tour.toml keys (unknown keys ignored; missing keys take defaults)

- [ ] fighter: tournament fighter name, default Ryu — `crates/sf-engine/src/world_tour/native.rs:568` (`fighter`)
- [ ] era: era family name, default SF1+ — `crates/sf-engine/src/world_tour/native.rs:575` (`era`)
- [ ] revision: revision name, default SF1+ — `crates/sf-engine/src/world_tour/native.rs:576` (`revision`)
- [ ] loadout: loadout name or Default — `crates/sf-engine/src/world_tour/native.rs:577` (`loadout`)
- [ ] current_node: map node id (18 nodes: jp/us/cn/en 1-4, th-1, th-2), default first node; reset to first if locked — `crates/sf-engine/src/world_tour/native.rs:578` (`current_node`)
- [ ] rpg: true/false, default true: RPG stat bonuses on — `crates/sf-engine/src/world_tour/native.rs:579` (`rpg`)
- [ ] xp: integer, default 0 — `crates/sf-engine/src/world_tour/native.rs:584` (`xp`)
- [ ] attack: stat 0-5, default 0 — `crates/sf-engine/src/world_tour/native.rs:585` (`attack`)
- [ ] defense: stat 0-5, default 0 — `crates/sf-engine/src/world_tour/native.rs:586` (`defense`)
- [ ] speed: stat 0-5, default 0 — `crates/sf-engine/src/world_tour/native.rs:587` (`speed`)
- [ ] perk: equipped perk VitalSpirit, MeterSurge, GuardMaster, AirGuard, IsmPlus or None (default) — `crates/sf-engine/src/world_tour/native.rs:588` (`perk`)
- [ ] cleared_nodes: list of cleared node ids, default empty — `crates/sf-engine/src/world_tour/native.rs:594` (`cleared_nodes`)
- [ ] unlocked_perks: list of perk names, default empty — `crates/sf-engine/src/world_tour/native.rs:599` (`unlocked_perks`)

### Replay file (.sf1replay, binary)

- [ ] Magic SF1R\x01 and a compatibility hash of version and git commit: replays from any other build are refused (logged, not listed) — `crates/sf-engine/src/replay/native.rs:26` (`MAGIC`)
- [ ] Stored per replay: id, title (max 120), fight kind, online flag, match rules, difficulty, round time, stage, country flag, seed, data hash, both fighters and styles — `crates/sf-engine/src/replay/native.rs:30` (`MatchReplay`)
- [ ] Stored per replay: per-frame pad inputs, paused-menu commands, and an optional music theme trailer (older layout without it still reads) — `crates/sf-engine/src/replay/native.rs:47` (`theme`)
- [ ] Limits: 2 hours of frames, 12,000 commands, 20 replays — `crates/sf-engine/src/replay/native.rs:18` (`REPLAY_LIMIT`)

### Netplay configuration and outside connections

- [ ] Netplay configuration is stored only as settings.toml keys (player_tag, delay, rollback, wired_only, HUD, port, lobby_url, relay) — `crates/sf-engine/src/front/settings.rs:26` (`Settings`)
- [ ] With lobby_url set, the game POSTs public room announcements/withdrawals to it and GETs the room list (JSON version 1, max 128 rooms) — `crates/sf-host/src/net/directory.rs:82` (`execute`)
- [ ] Internet rooms use the default relay relay.almamoto.com — `crates/sf-relay/src/endpoint.rs:10` (`DEFAULT_RELAY`)
- [ ] Room codes can be copied to and pasted from the clipboard (Windows) — `crates/sf-game/src/main.rs:734` (`RoomCodeShortcut`)

### ROM set: where it is looked for

- [ ] 1st: the --roms folder or archive — `crates/sf-host/src/roms.rs:69` (`roms_arg`)
- [ ] 2nd: roms/sf beside the executable — `crates/sf-host/src/roms.rs:72` (`exe_dir`)
- [ ] 3rd: roms/sf in the normal player folder — `crates/sf-host/src/roms.rs:74` (`app_dir`)
- [ ] 4th: settings.toml rom_folder — `crates/sf-host/src/roms.rs:76` (`rom_folder`)
- [ ] A source may be a folder, a .zip or a .7z; entries at top level or under sf/ are accepted — `crates/sf-host/src/roms/archive.rs:29` (`load_zip`)
- [ ] In a folder, ROM file names are matched in any letter case — `crates/sf-host/src/roms.rs:223` (`read_named`)
- [ ] Every file is checked for size and CRC-32 against the embedded manifest (MAME set sf, US set 1, six-button) — `crates/sf-host/src/roms.rs:34` (`MANIFEST`)
- [ ] ROM-missing screen offers RETRY, EXIT and browsing for folder or archive (system picker on Windows, in-game browser elsewhere) — `crates/sf-game/src/main.rs:353` (`RomMissing::open`)

### ROM files required (44)

- [ ] ROM sfd-19.2a (maincpu, 65536 bytes, CRC faaf6255) — `tools/reference/rom-manifest.json:7` (`sfd-19.2a`)
- [ ] ROM sfd-22.2c (maincpu, 65536 bytes, CRC e1fe3519) — `tools/reference/rom-manifest.json:15` (`sfd-22.2c`)
- [ ] ROM sfd-20.3a (maincpu, 65536 bytes, CRC 44b915bd) — `tools/reference/rom-manifest.json:23` (`sfd-20.3a`)
- [ ] ROM sfd-23.3c (maincpu, 65536 bytes, CRC 79c43ff8) — `tools/reference/rom-manifest.json:31` (`sfd-23.3c`)
- [ ] ROM sfd-21.4a (maincpu, 65536 bytes, CRC e8db799b) — `tools/reference/rom-manifest.json:39` (`sfd-21.4a`)
- [ ] ROM sfd-24.4c (maincpu, 65536 bytes, CRC 466a3440) — `tools/reference/rom-manifest.json:47` (`sfd-24.4c`)
- [ ] ROM sf-02.7k (audiocpu, 32768 bytes, CRC 4a9ac534) — `tools/reference/rom-manifest.json:55` (`sf-02.7k`)
- [ ] ROM sfu-00.1h (audio2, 131072 bytes, CRC a7cce903) — `tools/reference/rom-manifest.json:63` (`sfu-00.1h`)
- [ ] ROM sf-01.1k (audio2, 131072 bytes, CRC 86e0f0d5) — `tools/reference/rom-manifest.json:71` (`sf-01.1k`)
- [ ] ROM sf-39.2k (gfx1, 131072 bytes, CRC cee3d292) — `tools/reference/rom-manifest.json:79` (`sf-39.2k`)
- [ ] ROM sf-38.1k (gfx1, 131072 bytes, CRC 2ea99676) — `tools/reference/rom-manifest.json:87` (`sf-38.1k`)
- [ ] ROM sf-41.4k (gfx1, 131072 bytes, CRC e0280495) — `tools/reference/rom-manifest.json:95` (`sf-41.4k`)
- [ ] ROM sf-40.3k (gfx1, 131072 bytes, CRC c70b30de) — `tools/reference/rom-manifest.json:103` (`sf-40.3k`)
- [ ] ROM sf-25.1d (gfx2, 131072 bytes, CRC 7f23042e) — `tools/reference/rom-manifest.json:111` (`sf-25.1d`)
- [ ] ROM sf-28.1e (gfx2, 131072 bytes, CRC 92f8b91c) — `tools/reference/rom-manifest.json:119` (`sf-28.1e`)
- [ ] ROM sf-30.1g (gfx2, 131072 bytes, CRC b1399856) — `tools/reference/rom-manifest.json:127` (`sf-30.1g`)
- [ ] ROM sf-34.1h (gfx2, 131072 bytes, CRC 96b6ae2e) — `tools/reference/rom-manifest.json:135` (`sf-34.1h`)
- [ ] ROM sf-26.2d (gfx2, 131072 bytes, CRC 54ede9f5) — `tools/reference/rom-manifest.json:143` (`sf-26.2d`)
- [ ] ROM sf-29.2e (gfx2, 131072 bytes, CRC f0649a67) — `tools/reference/rom-manifest.json:151` (`sf-29.2e`)
- [ ] ROM sf-31.2g (gfx2, 131072 bytes, CRC 8f4dd71a) — `tools/reference/rom-manifest.json:159` (`sf-31.2g`)
- [ ] ROM sf-35.2h (gfx2, 131072 bytes, CRC 70c00fb4) — `tools/reference/rom-manifest.json:167` (`sf-35.2h`)
- [ ] ROM sf-15.1m (gfx3, 131072 bytes, CRC fc0113db) — `tools/reference/rom-manifest.json:175` (`sf-15.1m`)
- [ ] ROM sf-16.2m (gfx3, 131072 bytes, CRC 82e4a6d3) — `tools/reference/rom-manifest.json:183` (`sf-16.2m`)
- [ ] ROM sf-11.1k (gfx3, 131072 bytes, CRC e112df1b) — `tools/reference/rom-manifest.json:191` (`sf-11.1k`)
- [ ] ROM sf-12.2k (gfx3, 131072 bytes, CRC 42d52299) — `tools/reference/rom-manifest.json:199` (`sf-12.2k`)
- [ ] ROM sf-07.1h (gfx3, 131072 bytes, CRC 49f340d9) — `tools/reference/rom-manifest.json:207` (`sf-07.1h`)
- [ ] ROM sf-08.2h (gfx3, 131072 bytes, CRC 95ece9b1) — `tools/reference/rom-manifest.json:215` (`sf-08.2h`)
- [ ] ROM sf-03.1f (gfx3, 131072 bytes, CRC 5ca05781) — `tools/reference/rom-manifest.json:223` (`sf-03.1f`)
- [ ] ROM sf-17.3m (gfx3, 131072 bytes, CRC 69fac48e) — `tools/reference/rom-manifest.json:231` (`sf-17.3m`)
- [ ] ROM sf-18.4m (gfx3, 131072 bytes, CRC 71cfd18d) — `tools/reference/rom-manifest.json:239` (`sf-18.4m`)
- [ ] ROM sf-13.3k (gfx3, 131072 bytes, CRC fa2eb24b) — `tools/reference/rom-manifest.json:247` (`sf-13.3k`)
- [ ] ROM sf-14.4k (gfx3, 131072 bytes, CRC ad955c95) — `tools/reference/rom-manifest.json:255` (`sf-14.4k`)
- [ ] ROM sf-09.3h (gfx3, 131072 bytes, CRC 41b73a31) — `tools/reference/rom-manifest.json:263` (`sf-09.3h`)
- [ ] ROM sf-10.4h (gfx3, 131072 bytes, CRC 91c41c50) — `tools/reference/rom-manifest.json:271` (`sf-10.4h`)
- [ ] ROM sf-05.3f (gfx3, 131072 bytes, CRC 538c7cbe) — `tools/reference/rom-manifest.json:279` (`sf-05.3f`)
- [ ] ROM sf-27.4d (gfx4, 16384 bytes, CRC 2b09b36d) — `tools/reference/rom-manifest.json:287` (`sf-27.4d`)
- [ ] ROM sf-37.4h (tilerom, 65536 bytes, CRC 23d09d3d) — `tools/reference/rom-manifest.json:295` (`sf-37.4h`)
- [ ] ROM sf-36.3h (tilerom, 65536 bytes, CRC ea16df6c) — `tools/reference/rom-manifest.json:303` (`sf-36.3h`)
- [ ] ROM sf-32.3g (tilerom, 65536 bytes, CRC 72df2bd9) — `tools/reference/rom-manifest.json:311` (`sf-32.3g`)
- [ ] ROM sf-33.4g (tilerom, 65536 bytes, CRC 3e99d3d5) — `tools/reference/rom-manifest.json:319` (`sf-33.4g`)
- [ ] ROM mb7114h.12k (proms, 256 bytes, CRC 75af3553) — `tools/reference/rom-manifest.json:327` (`mb7114h.12k`)
- [ ] ROM mb7114h.11h (proms, 256 bytes, CRC c0e56586) — `tools/reference/rom-manifest.json:335` (`mb7114h.11h`)
- [ ] ROM mb7114h.12j (proms, 256 bytes, CRC 4c734b64) — `tools/reference/rom-manifest.json:343` (`mb7114h.12j`)
- [ ] ROM mmi-7603.13h (proms, 32 bytes, CRC 06bcda53) — `tools/reference/rom-manifest.json:351` (`mmi-7603.13h`)

### sf-game command line and environment (shipped)

- [ ] --roms <folder or archive>: ROM source tried first — `crates/sf-game/src/main.rs:88` (`--roms`)
- [ ] --console: show the log live in a console (Windows) — `crates/sf-game/src/main.rs:168` (`--console`)
- [ ] --version / -V: print edition, version and commit, then exit — `crates/sf-game/src/main.rs:173` (`--version`)
- *(information, not held: ruling 2, developer only)* --stage <name>: fight Local/Training overhaul matches on a named background-bank stage (developer) — `crates/sf-game/src/main.rs:94` (`--stage`)
- *(information, not held: ruling 2, developer only)* --stronger-cpu: stronger Fair CPU and the CPU STYLE rows (developer) — `crates/sf-game/src/main.rs:466` (`--stronger-cpu`)
- *(information, not held: ruling 2, developer only)* smoke: host smoke check of pads, window, looks, settings files and ROM lookup (developer) — `crates/sf-game/src/main.rs:177` (`smoke`)
- *(information, not held: ruling 2, developer only)* smoke --frame-delay-sweep: try every frame delay (developer) — `crates/sf-game/src/main.rs:966` (`--frame-delay-sweep`)
- *(information, not held: ruling 2, developer only)* smoke --sharp: run the sweep with the CRT look off (developer) — `crates/sf-game/src/main.rs:989` (`--sharp`)
- *(information, not held: ruling 2, developer only)* smoke --look <id>: check only that built-in look beside Arcade Cabinet (developer) — `crates/sf-game/src/main.rs:972` (`--look`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-usf2: Ultra SFII Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:182` (`--evil-ryu-usf2`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-alpha2: Alpha 2 Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:183` (`--evil-ryu-alpha2`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-alpha3-a: Alpha 3 A-ISM Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:184` (`--evil-ryu-alpha3-a`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-alpha3-v: Alpha 3 V-ISM Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:185` (`--evil-ryu-alpha3-v`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-alpha3-x: Alpha 3 X-ISM Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:186` (`--evil-ryu-alpha3-x`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-ae2012: AE 2012 Ultra I Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:187` (`--evil-ryu-ae2012`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-ae2012-ultra2: AE 2012 Ultra II Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:188` (`--evil-ryu-ae2012-ultra2`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-usf4: USF4 Evil Ryu vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:189` (`--evil-ryu-usf4`)
- *(information, not held: ruling 2, developer only)* --kage-sfv: SFV Kage (V-Skill I / V-Trigger I) vs Sagat playtest (developer) — `crates/sf-game/src/main.rs:190` (`--kage-sfv`)
- *(information, not held: ruling 2, developer only)* --kage-sfv-ii: SFV Kage (V-Skill II / V-Trigger II) playtest (developer) — `crates/sf-game/src/main.rs:191` (`--kage-sfv-ii`)
- *(information, not held: ruling 2, developer only)* --evil-ryu-sf6: SF6 what-if Evil Ryu playtest (developer) — `crates/sf-game/src/main.rs:192` (`--evil-ryu-sf6`)
- [ ] Environment: RECOMPLAUNCHER_DATA (player folder) — `crates/sf-engine/src/user_folder.rs:52` (`LAUNCHER_DATA`)
- [ ] Environment: APPDATA (Windows player folder) — `crates/sf-engine/src/user_folder.rs:57` (`APPDATA`)
- [ ] Environment: XDG_DATA_HOME, then HOME (Linux player folder) — `crates/sf-engine/src/user_folder.rs:60` (`XDG_DATA_HOME`)
- [ ] Environment: HOME, then USERPROFILE: where the in-game ROM browser starts — `crates/sf-host/src/roms.rs:124` (`browse_start`)

### sf-relay (shipped relay server binary)

- [ ] --listen <addr>: listen address, default 0.0.0.0:7443 — `crates/sf-relay/src/main.rs:52` (`--listen`)
- [ ] --cert <pem>: certificate chain (required to serve) — `crates/sf-relay/src/main.rs:53` (`--cert`)
- [ ] --key <pem>: PKCS #8 private key (required to serve) — `crates/sf-relay/src/main.rs:54` (`--key`)
- [ ] --check <host>: health check of a relay with certificate verification — `crates/sf-relay/src/main.rs:55` (`--check`)
- [ ] --min-days <n>: with --check, fail if the certificate expires within n days — `crates/sf-relay/src/main.rs:56` (`--min-days`)

### Developer binaries (not in the release packages)

- *(information, not held: ruling 2, developer only)* sf-dev with no command: versus scene in a window (developer) — `crates/sf-dev/src/main.rs:140` (`run_versus`)
- *(information, not held: ruling 2, developer only)* sf-dev --version / -V (developer) — `crates/sf-dev/src/main.rs:121` (`--version`)
- *(information, not held: ruling 2, developer only)* sf-dev cpu (developer) — `crates/sf-dev/src/main.rs:122` (`cpu`)
- *(information, not held: ruling 2, developer only)* sf-dev power-on (developer) — `crates/sf-dev/src/main.rs:123` (`power-on`)
- *(information, not held: ruling 2, developer only)* sf-dev select (developer) — `crates/sf-dev/src/main.rs:124` (`select`)
- *(information, not held: ruling 2, developer only)* sf-dev era-hud [era1] [era2] [ruled|blocks|plate] (developer) — `crates/sf-dev/src/main.rs:125` (`era-hud`)
- *(information, not held: ruling 2, developer only)* sf-dev music (developer) — `crates/sf-dev/src/main.rs:126` (`music`)
- *(information, not held: ruling 2, developer only)* sf-dev smoke (developer) — `crates/sf-dev/src/main.rs:127` (`smoke`)
- *(information, not held: ruling 2, developer only)* sf-dev kit (developer) — `crates/sf-dev/src/main.rs:128` (`kit`)
- *(information, not held: ruling 2, developer only)* sf-dev kit-sound-test (developer) — `crates/sf-dev/src/main.rs:129` (`kit-sound-test`)
- *(information, not held: ruling 2, developer only)* sf-dev record <cpu|versus> <session.tsv> (developer) — `crates/sf-dev/src/main.rs:130` (`record`)
- *(information, not held: ruling 2, developer only)* sf-dev record-synthetic <session.tsv> (developer) — `crates/sf-dev/src/main.rs:131` (`record-synthetic`)
- *(information, not held: ruling 2, developer only)* sf-dev convert <session.tsv> <scenario.json> [id] (developer) — `crates/sf-dev/src/main.rs:132` (`convert`)
- *(information, not held: ruling 2, developer only)* sf-dev verify <session.tsv> <scenario.json> <run-a> <run-b> (developer) — `crates/sf-dev/src/main.rs:133` (`verify`)
- *(information, not held: ruling 2, developer only)* sf-dev rebind <input> <Key> [bindings.toml] (developer) — `crates/sf-dev/src/main.rs:134` (`rebind`)
- *(information, not held: ruling 2, developer only)* sf-dev preset [name [file]] | preset set <key> <value> [file] (developer) — `crates/sf-dev/src/main.rs:135` (`preset`)
- *(information, not held: ruling 2, developer only)* sf-dev replay <cpu|versus> <scenario.json> [window_frames] (developer) — `crates/sf-dev/src/main.rs:136` (`replay`)
- *(information, not held: ruling 2, developer only)* sf-dev combo-sweep, combo-replay, combo-verify <replay.json | fighter folder signatures... | --command file>, --help (developer) — `crates/sf-dev/src/main.rs:137` (`combo-sweep`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-idle --fixture-capture --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:48` (`capture-idle`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-versus --fixture-capture --scenario --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:66` (`capture-versus`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-crouch --fixture-capture --scenario --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:87` (`capture-crouch`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-jump --fixture-capture --scenario --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:108` (`capture-jump`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-punch --fixture-capture --scenario --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:129` (`capture-punch`)
- *(information, not held: ruling 2, developer only)* sf-engine capture-cpu --fixture-capture --roms --manifest --out (developer) — `crates/sf-engine/src/main.rs:150` (`capture-cpu`)
- *(information, not held: ruling 2, developer only)* sf-compare verify-roms --manifest --roms (developer) — `crates/sf-compare/src/main.rs:31` (`VerifyRoms`)
- *(information, not held: ruling 2, developer only)* sf-compare compare --scenario --reference --candidate --candidate-kind <reference|native> --roms --manifest --from --to --fields (developer) — `crates/sf-compare/src/main.rs:40` (`Compare`)
- *(information, not held: ruling 2, developer only)* sf-audio compare-writes --taps --native-capture --native-from --roms --manifest --from-frame --to-frame (developer) — `crates/sf-audio/src/main.rs:70` (`CompareWrites`)
- *(information, not held: ruling 2, developer only)* sf-audio compare-dac --taps --native-capture --native-from --roms --manifest --hook-dir (developer) — `crates/sf-audio/src/main.rs:80` (`CompareDac`)
- *(information, not held: ruling 2, developer only)* sf-audio measure --a --b --a-start --b-start --seconds (developer) — `crates/sf-audio/src/main.rs:89` (`Measure`)
- *(information, not held: ruling 2, developer only)* sf-audio hook-wav --hook-dir --out (developer) — `crates/sf-audio/src/main.rs:106` (`HookWav`)
- *(information, not held: ruling 2, developer only)* sf-audio compare-opm --taps --hook-dir (developer) — `crates/sf-audio/src/main.rs:114` (`CompareOpm`)
- *(information, not held: ruling 2, developer only)* sf-audio compare-music --taps --capture --fixture-frame --to-frame --idle-phase --power-on --wav --hook-dir --roms --manifest (developer) — `crates/sf-audio/src/main.rs:123` (`CompareMusic`)
- *(information, not held: ruling 2, developer only)* sf-audio render --taps --native-capture --native-from --roms --manifest --from-frame --to-frame --out (developer) — `crates/sf-audio/src/main.rs:154` (`Render`)
- *(information, not held: ruling 2, developer only)* sf-audio render-score --score --out --seconds --roms --manifest (developer) — `crates/sf-audio/src/main.rs:165` (`RenderScore`)
- *(information, not held: ruling 2, developer only)* sf-audio voice-encode --wav --vox --heard (developer) — `crates/sf-audio/src/main.rs:181` (`VoiceEncode`)
- *(information, not held: ruling 2, developer only)* sf-audio voice-rom-sample --command --out --roms --manifest (developer) — `crates/sf-audio/src/main.rs:192` (`VoiceRomSample`)
- *(information, not held: ruling 2, developer only)* sf-audio voice-pack --plan --out (developer) — `crates/sf-audio/src/main.rs:207` (`VoicePack`)
- *(information, not held: ruling 2, developer only)* Environment SF_MUSIC_TRACE=<from>..<to>: music CPU trace window in seconds (developer) — `crates/sf-audio/src/check.rs:922` (`SF_MUSIC_TRACE`)
- *(information, not held: ruling 2, developer only)* sf-art review <fighter> --port 8787 --recipes <dir> --review <file>; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:129` (`review`)
- *(information, not held: ruling 2, developer only)* sf-art palettes --port 8788 --dump <folder>; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:134` (`palettes`)
- *(information, not held: ruling 2, developer only)* sf-art palette <fighter>; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:135` (`palette`)
- *(information, not held: ruling 2, developer only)* sf-art reference <fighter> <code> <large|small> <rows> <cols> <out.png>; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:144` (`reference`)
- *(information, not held: ruling 2, developer only)* sf-art pack <fighter> <pose> <picture.png> --canvas keep; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:155` (`pack`)
- *(information, not held: ruling 2, developer only)* sf-art budget; also --roms, --pack (developer) — `crates/sf-art/src/main.rs:109` (`budget`)

### Launcher manifest: recomplauncher.json

- [ ] Manifest format 1 with the recomplauncher.com schema — `recomplauncher.json:3` (`format`)
- [ ] Repository named: the owner's `sf1-port` — `recomplauncher.json:4` (`repo`)
- [ ] Input "game": the arcade ROM set (MAME sf, US set 1, six-button) as sf.zip, sf.7z or a folder — `recomplauncher.json:8` (`inputs.label`)
- [ ] Input help: keep original ROM file names; other regional sets are refused at start — `recomplauncher.json:9` (`inputs.help`)
- [ ] Input formats: zip/7z file or folder — `recomplauncher.json:10` (`inputs.formats`)
- [ ] Starts sf-game.exe or sf-game — `recomplauncher.json:14` (`start.program`)
- [ ] Start arguments: --roms {input:game} — `recomplauncher.json:15` (`start.args`)
- [ ] Save promised: {data}/settings.toml — `recomplauncher.json:18` (`saves`)
- [ ] Save promised: {data}/match_config.toml — `recomplauncher.json:19` (`saves`)
- [ ] Save promised: {data}/bindings.toml — `recomplauncher.json:20` (`saves`)
- [ ] Save promised: {data}/world_tour.toml — `recomplauncher.json:21` (`saves`)
- [ ] Save promised: {data}/replays — `recomplauncher.json:22` (`saves`)
- [ ] Save promised: {data}/shaders/saved — `recomplauncher.json:23` (`saves`)
- [ ] Editable config "main": TOML at {data}/settings.toml — `recomplauncher.json:25` (`config`)
- [ ] Logs folder: {data} — `recomplauncher.json:33` (`folders.logs`)
- [ ] Launcher setting Mode: Fullscreen (default) or Windowed (writes fullscreen) — `recomplauncher.json:37` (`settings.mode`)
- [ ] Launcher setting Window scale: 2x-5x, default 3, shown when windowed; the game stops at the largest that fits (writes scale) — `recomplauncher.json:46` (`settings.scale`)
- [ ] Launcher setting Aspect: True 4:3 (default), 4:3 integer, Square pixels, Fill (writes aspect) — `recomplauncher.json:58` (`settings.aspect`)
- [ ] Launcher setting V-Sync: On (default) or Off; promises no tearing when on — `recomplauncher.json:69` (`settings.vsync`)
- [ ] Launcher setting Master volume: slider 0-10, default 10 — `recomplauncher.json:78` (`settings.master`)
- [ ] Requires Windows 10 or later — `recomplauncher.json:84` (`system.windows`)
- [ ] Requires Linux glibc 2.35 or later — `recomplauncher.json:85` (`system.linux`)
- [ ] Launcher looks disallowed: the game has its own CRT looks at Settings, Video, CRT LOOK — `recomplauncher.json:87` (`looks`)

### Launcher manifest: .recomp.json

- [ ] Schema recomp.fyi v1 — `.recomp.json:2` (`$schema`)
- [ ] Game: Street Fighter — `.recomp.json:3` (`game`)
- [ ] Wikidata Q1503511 — `.recomp.json:4` (`wikidata`)
- [ ] System: Arcade — `.recomp.json:5` (`system`)
- [ ] Type: port — `.recomp.json:6` (`type`)
- [ ] Original region USA — `.recomp.json:8` (`original.region`)
- [ ] Original revision US set 1 (six-button) — `.recomp.json:9` (`original.revision`)
- [ ] Project name: Street Fighter: The World Tournament — Anniversary Edition — `.recomp.json:11` (`project`)
- [ ] Status: released — `.recomp.json:12` (`status`)
- [ ] Targets: Windows, Linux, Steam Deck — `.recomp.json:13` (`targets`)
- [ ] Approach: routine-by-routine translation of the 68000 game and Z80 sound programs into native Rust — `.recomp.json:18` (`approach`)
- [ ] Maintainer: the owner, with a GitHub link — `.recomp.json:19` (`maintainers`)
- [ ] Claim: The original 1987 program runs untouched and can be booted from the Main Menu — `.recomp.json:25` (`notes`)
- [ ] Claim: All twelve tournament fighters are playable — `.recomp.json:25` (`notes`)
- [ ] Claim: Fighting styles from the later games — `.recomp.json:25` (`notes`)
- [ ] Claim: Training tools — `.recomp.json:25` (`notes`)
- [ ] Claim: Rollback netplay with live spectating — `.recomp.json:25` (`notes`)
- [ ] Claim: Dramatic Battle co-op through the optional art pack — `.recomp.json:25` (`notes`)
- [ ] Claim: Windows and Linux builds ship on each release; the Linux build runs on Steam Deck — `.recomp.json:25` (`notes`)
- [ ] Claim: No macOS build yet — `.recomp.json:25` (`notes`)

### Release package contents

- [ ] Package holds sf-game, the shaders folder and the art, voice and music packs under assets — `tools/release/package-windows.ps1:76` (`Copy-Item`)
- [ ] Package holds README.md, THIRD_PARTY_NOTICES.md, Cargo.lock, recomplauncher.json — `tools/release/package-windows.ps1:79` (`npFile`)
- [ ] Package holds docs/netplay.md, licenses/, BUILD.txt and QUICKSTART.txt — `tools/release/package-windows.ps1:82` (`docs`)

### Questions raised here

- No high-score or unlock file was found beyond world_tour.toml: the files loaded and saved are settings, match config, bindings, World Tour, replays and looks. Should the inventory record "1987 high scores are not persisted" as a line?
- A world_tour.toml that fails to parse gets no .rejected copy, and a later World Tour change would overwrite it. Intended behaviour to carry over, or a defect to fix?
- Replays are tied to version and git commit, so none survive a new build (including the new engine). Is "old replays are refused" acceptable at cut-over? Refused files are not listed but still count toward the 20 kept on disk when a new save prunes the oldest.
- Must cut-over read the player's existing settings.toml, match_config.toml, bindings.toml and world_tour.toml, including the legacy migrations listed? The brief does not say.
- lobby_url, cabinet_dsw1 and cabinet_dsw2 have no Settings row (file-only). Are they promised content?
- The [tour] keys in match_config.toml are described in code as legacy; no gameplay reader was checked. Keep as lines?
- recomplauncher.json offers window scale 2x-5x only, while the file accepts 1-20. Its saves list omits sf-game.log, .rejected copies, drop-in looks outside saved/ and roms/ in the player folder.
- .recomp.json says Dramatic Battle needs "the optional art pack", while the release packages include the art pack. Which wording is right?
- .recomp.json feature claims (Main Menu 1987 boot, styles, training, netplay spectating, Dramatic co-op) were listed as claims only; I did not verify them against code (other sections cover them).
- Are developer binaries (sf-dev, sf-engine, sf-compare, sf-audio, sf-art) and their flags part of the inventory held at cut-over, or listed for information only? Their in-window hotkeys and output files were not inventoried.
- Test-only environment variables SF_LOOK_IDS, SF_LOOKS and SF_ROUNDS (a hand-run GPU measurement in crates/sf-host/src/look.rs) were left out. Confirm they are not wanted.

