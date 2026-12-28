---
status: accepted; the fourth of phase 3's first list, in docs/design/2026-12-25-decomp-foundation-design.md (CT4, #472)
---

# A fighter's commands and strengths are his data

The 1987 player handler reads its three commands (the Tatsumaki's, the Shoryuken's and the Hadoken's) and its six strength tables from the ROM for every player alike. ADR-0041 left them there, as they belong to no fighter. The era styles need fighters whose specials and buttons are their own, and more moves than a 1987 player's 31.

Decided under the maintainer's word to take the builder's recommendations on technical decisions.

## The data

- `FighterData` gains `controls`: his `commands`, in the order the trackers follow them, and his `strengths`. `FighterData.v4` adds them to the digest.
- A `Command` is three `Direction`s in turn, its button, where the stick is as the button fires it (`Fires`: walking forward, walking back, or crouched forward), and the move it starts. A direction is as the handler has it, forward and back in place of right and left.
- A `StrengthTable` is what a button picks by its strength: none at `above` or less, then the first, second or third move by `from`. `Strengths` has one for each button standing and low, and the low punches forward and back. A jump's attack (ADR-0041) now holds the same table, so one pick serves both.
- The ROM loader gives every fighter it loads the handler's controls, from where the handler has them, and their bytes join the book's sources. A fight with them cleared shows the handler reads the typed data.
- A move is a number up to 255. A fighter may have as many moves as his data has headers; a command or a table may start any of them.

## How the handler takes them

- The trackers follow the player's fighter's commands, by their place in his list. A player has `MOST_COMMANDS` (8) trackers; the projection's player structure has room for the 1987 three, so it shows the first three.
- What the handler did by naming a special it now does by where the special fires. An attack in place and a low attack end the commands fired walking forward (the Hadoken's); a move from a walk ends those fired walking (the Hadoken's and the Tatsumaki's). A button walking fires the first done command of that button fired that way; crouched forward, of those fired crouched forward (the Shoryuken). For the 1987 three this is what the handler did.
- The original's quirks stay, said in the same terms: with the stick to the left, a command fired walking becomes the first done command fired walking back (a Hadoken becomes the Tatsumaki); the command fired crouched forward keeps its stage once taken.
- The engine's options keep their shapes. The easier commands' extra directions belong to the Shoryuken's motion and the Hadoken's, by their directions, so a fighter with the same motion has them.
- A player with no fighter of the book's, as before one is chosen, takes the handler's as the book loaded them, so a fight with their bytes cleared plays the same; with no fighter loaded at all, the ROM's.

## The checks

- A file is refused if it has more commands than a player has trackers, or a strength table whose last step a button can reach. A fighter given from Rust with too many commands is refused as he is given.
- A command or a table may name a move the fighter does not have. As in 1987, where the CPU's ten have the handler's commands for Ryu's specials, it starts nothing.

## Proof

- Each of the twelve has the handler's controls, the same as the test fighter's, which are written out by hand from the ROM's bytes.
- Ryu and Ken fight with the controls' bytes cleared as they do with them, and so does the one-player game with the twelve (ADR-0041's fights, which make every special and normal). With the handler made to read the ROM, they fail, and so do the two tests below; that check was run by hand, and no test keeps it.
- Bad files are refused: more commands than a player follows, and a strength table a button reads past.
- The test fighter's own command, back, down, forward and a kick, starts his 32nd move; without it the same motion never does.
- A fighter with 40 moves starts each of them by a command, seen as it fires; the same motion without the command starts only what it makes anyway.
- The copied proof, with its recordings, passes: the 1987 game plays as it did.

## Not done

- The directions a stick's bits make, and the reading past the tables of an impossible direction, stay the handler's.
- What the CPU's fighters press is the CPU's (phase 2); their controls are the handler's and unused while the CPU plays them.
- A special that fires from somewhere other than the three places the handler looks waits for a style that needs one.
