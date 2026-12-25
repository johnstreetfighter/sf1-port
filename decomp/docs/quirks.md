# Quirks

What the 1987 program does that its authors can hardly have meant, or that a player may take for a bug. The engine keeps every one: the code that makes it happen says "kept deliberately" in its comment, and the comparisons with MAME hold it there.

Thirteen of them, or groups of them, have a switch already: see [Optional fixes](optional-fixes.md). The owner chose the last three from this page (#63). It has the others, to choose more from.

The effects below are read from the program. Only those marked *recorded* have a MAME recording made to show them.

## In a fight

| Quirk | What a player sees | Where |
| --- | --- | --- |
| Light and medium together count as heavy. | Both light and medium punches (or kicks), held at once, give the heavy attack. | `inputs/buttons.rs` |
| A press is kept through a hit, however early it came. | A button let go at the start of a hit still gives its attack as the hit ends (*recorded*, `sf-blocks-06`). | `fighters/input.rs` |
| Two bodies are kept apart by the wrong reaches: up of the upper one, down of the lower one. | Fighters at different heights push each other, or do not, a little off from where they touch. | `fighters/place.rs` |
| A hit that comes just as a pose ends cuts the steps left to two, not the pose. | The hit fighter's old move is cut short differently, by frames. | `hits/damage.rs` |
| An attack's box meets a projectile even in a frame that cannot hit. | A shuriken is struck down, or a Hadoken put out, by an arm or a leg that would hit no fighter. | `hits/projectiles.rs` |

## The CPU's fighters

| Quirk | What a player sees | Where |
| --- | --- | --- |
| One range check has the distance's low byte only. | More than 255 pixels away, the CPU may choose its next move for a distance it is not at. | `opponent/mod.rs` |
| On the lowest difficulty, the later route has the other route's table of moves. | The CPU picks its moves from the same table on both routes, where the other settings have two. | `opponent/tables.rs` |
| The CPU counts its waits in the height of its fighter's inner hit box. | While it waits, the box a hit is looked for in is another height. | `opponent/mod.rs`, `fighters/state.rs` |

## Scores and rounds

| Quirk | What a player sees | Where |
| --- | --- | --- |
| A number's lowest four bits are counted one too many, unless they are 0. | A winner's vitality of 45 is tallied as 46. | `display/decimal.rs` |

## Screens and coins

| Quirk | What a player sees | Where |
| --- | --- | --- |
| The second player's start button alone starts a game for two. | One person can start a two-player game. | `flow/start.rs` |
| The first country is chosen only by a direction that is alone. | A diagonal, or a button held with it, does nothing. | `flow/select.rs` |
| The country select clears its old heading a row too low as it leaves. | None: the text is off until the next screen clears it all. | `flow/select.rs` |
| A new record's blink clears more cells than the record has. | Whatever is beside the score and the initials goes too. | `flow/ranking.rs` |
| A coin counts after one frame, where two are meant. | None: any real coin is held longer. | `inputs/coins.rs` |
| The service mode's sound choice misses the button on some frames. | A press while the stick is held may not play. | `service/input.rs` |
| The scroll test's last number is a line too high. | As it says. | `service/scroll.rs` |
| The sprite test's fifth step shows what the next page's first does. | The same sprites twice. | `service/sprites.rs` |

## Sound

| Quirk | What a player hears | Where |
| --- | --- | --- |
| Each new key of a sliding effect moves its note again. | The slide goes further than its data says. | `sf-audio`, `music/effects.rs` |
| Stopping an effect that is not there restores every free channel. | Nothing known. | `music/intake.rs` |
| The saved tune is one byte short. | Nothing known: it is the last channel's third repeat counter. | `music/layout.rs` |
| A full queue of sounds is written over. | With very many sounds at once, some would be lost. | `scheduler/sound.rs` |
| A sample of no length plays half a byte. | Nothing known. | `samples.rs` |
| Sound numbers past the tables read what follows them. | Only the service mode's sound test can ask for one. | `music/layout.rs`, `samples.rs` |

## Those that never show

Three that were on the lists above were measured in 240 random games for #63, and never changed what happened:

- **A jump kick clears a punch that is waiting, not a kick.** None is ever waiting: once a button is held for the jump's top the fighter counts as attacking, and its player's other presses are cleared in every frame. All 1,302 jump attacks found none.
- **The Shoryuken's motion stays at its last step.** The next one begins with forward, so the stick leaves down-forward anyway. One frame of that forward is lost if it comes within 18 frames; every Shoryuken was the same with the step cleared.
- **The CPU's side has a score, which is compared with the top score.** Nothing adds to it: it stays 0.

The rest are in the code for exactness, and no fix would change the game: nothing calls the routine, or no value the game has reaches the case. They are signed comparisons of numbers that are always small; counts of 0 that mean 256; counters that are compared with one exact value; carries and borrows past a number's first digit; impossible stick directions; streams with a call where none in the ROM has one; and a TIME that is drawn twice in the same place. `grep -rni "deliberately" crates/sf-engine/src crates/sf-audio/src` finds them all.
