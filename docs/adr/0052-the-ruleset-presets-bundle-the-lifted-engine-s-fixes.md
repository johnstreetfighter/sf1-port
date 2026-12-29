---
status: accepted (CT7a, #505); the host passes the chosen preset since ADR-0055
---

# The ruleset presets bundle the lifted engine's fixes

CT7 (#475) moves the five ruleset presets and the core toggles onto the lifted engine. It was split into CT7a to CT7d. CT7a brings the presets and lets side-by-side play (ADR-0051) run under them, so that each toggle's ticket can show its effect against the old engine. The lifted engine already had fifteen of the translation's toggles as sf1-decomp's optional fixes. sf1-decomp had removed the presets, which only bundled them.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## Decision

- **The presets are the lifted config's.** `config::Preset` names the five presets by the translation's keys and names: Definitive Overhaul, Faithful 1987, Classic Competitive, Pure Footsies (1987+) and Custom. A preset is read by its key, its name or an old name of Classic Competitive's, in any case.
- **Each preset sets the fixes it sets in the translation, for the fixes both engines have.** `OptionalFixes::for_preset` follows `CoreToggles::for_preset`:
  - The control fixes, no fireball slowdown, the real second timer and the fair CPU are on in all but Faithful 1987. The control fixes are attacks on the press, specials on the release, the recovery buffer, lenient commands, the walk left at once, jump attacks at any point, the fast pre-jump, and standard guards.
  - Lenient commands are off in Pure Footsies.
  - Balanced Roster is on in Definitive Overhaul and Custom.
  - Chip death and the three fixes only sf1-decomp has are on in none.
  - The windows are the defaults in each.
- **Balanced Roster is set by its lifted switch.** Whether that switch is the whole of the translation's Balanced Roster is CT10's (#478) to show.
- **The other parts of a preset are left to later tickets.** In the translation a preset also sets:
  - true combos, cancels and throws (CT8, CT9);
  - the roster options and SF1+ rules (CT10);
  - the gauge mode, comeback scaling and raw Drive Rush (CT11 and the era tickets);
  - the Modern-scheme damage penalty (the control schemes).
  The lifted engine has none of these yet, so its presets leave them out.
- **The match names its preset.** `MatchConfig` gains `preset`:
  - `apply_preset` chooses a preset and sets its fixes. Custom keeps the fixes as they are.
  - A fix set to a value its preset does not have, by name or by its setter, makes the match Custom, as the translation's `sync_preset` does.
  - The preset names the fixes and changes nothing of the game itself, so the hash takes the fixes alone and the gameplay hash is unchanged.
- **A file names its preset before its fixes.** `to_toml` writes a `preset` key first. `from_toml` starts the fixes as that preset sets them: Custom starts as Definitive Overhaul's, as in the translation. It refuses a `preset` key after a fix, because a preset that came later would quietly undo the fixes before it. The translation accepts the key anywhere. A file naming no preset is the 1987 game, as the lifted engine's files always were. The translation's default is Definitive Overhaul.
- **The decomp audit allows the preset's name.** "Definitive Overhaul" is a bundle of the 1987 game's optional fixes, the same case as the "Balanced roster" phrase the audit already allows, so it is allowed the same way.
- **Side-by-side play takes a preset and fixes.** A situation's `rules` is a preset's key, read by each engine. Its `fixes` are set over the preset by each engine's own setting of the same name. A preset or fix either engine does not read refuses the situation, by its name.
- **A situation's written events are all it shows.** Each situation now lists every event both engines show, and no other. A buffered press that should be lost fails the run if it lands.

## Checks

- Each of the five presets sets the fixes it sets; Faithful 1987 is `OptionalFixes::faithful`, and the default is Faithful 1987. A preset is read by its key, its name and Classic Competitive's old names. Choosing a preset resets its fixes; a fix moved from its preset's value makes the match Custom, one set to it does not; choosing Custom keeps the fixes. A file reads what it writes, Custom included, and a `preset` key after a fix is refused with its line (`decomp/crates/sf-engine/tests/presets.rs`).
- Twenty-one Ryu-against-Ken situations play the same on both engines, frame for frame, and each shows exactly its written events:
  - Six are played under Classic Competitive or Pure Footsies (1987+), and both engines change the same way. Under Classic Competitive, Ryu's jab lands two frames sooner, because attacks come out on the press. Ken's Shoryuken lands nine frames sooner, and Ryu's Hadokens knock Ken out about 150 frames sooner, with no fireball slowdown.
  - Four show the recovery buffer and its window. Ryu's roundhouse is pressed in the last frames of a jab that lands at the tip of its reach. With every fix off, the press is lost. With the buffer on, it is kept and lands at frame 135. With a window of 2 it is lost, and with a window of 8 an earlier press is kept.
- A situation showing an event it is not written to show fails, by that event and its frame. So does one that names an event it does not show. A preset or fix an engine does not read refuses the situation.
- The copied proof passes with every fix off. Its one change for the presets: `sf-runner`'s test of the fixes' names leaves the `preset` key out.

## Found

Ryu's jab hits Ken, and he presses his forward kick while Ken is still reacting. With every fix off, the two engines part:
- The old engine lands the kick a frame sooner, at frame 132 against the lifted engine's 133.
- At the tip of the jab's reach, the old engine lands the kick and the lifted engine does not.

Both engines start the kick on the same frame, but Ken leaves his reaction to the jab (move 0x30) a frame later on the lifted engine. CT6's probe saw the same one-frame gap at frame 126.

Each engine passes MAME captures of its own, and neither set has this case: a person's fighter in versus, hit again as his reaction to a jab ends. So which engine has it right is not known. The situations here keep away from it, and it is not listed as intended. Settling it needs a MAME capture of the case.

## Not done

- No player chooses a preset in the lifted game. The host's lifted runs take every fix off (ADR-0042, and a host test holds it). The host's passing the match's rules to the lifted game is #475's "a match's rules are chosen as they are today". No sub-ticket carries it yet. Until it is done, the content inventory's preset lines and the recovery buffer's are left open.
- Definitive Overhaul and Custom are not played side by side. They turn on the translation's throws, combos and cancels, and its roster and SF1+ rules, which the lifted engine does not have yet.
- The one-frame gap in Ken's reaction, above.
