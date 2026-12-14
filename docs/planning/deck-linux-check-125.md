# Steam Deck check for the Linux build (#125)

The Deck in Desktop Mode is our real-hardware Linux check (cross-platform plan, 2026-11-17). Run the archive from the **Linux release** workflow on main, and note each result as pass, fail or a short remark.

## Setup

1. On the Deck, switch to **Desktop Mode** (Steam button → Power → Switch to Desktop).
2. Download the `sf1-port-…-linux-x86_64.tar.gz` artifact and its `.sha256` file to `~/Downloads`. Then, in Konsole:
   ```bash
   cd ~/Downloads && sha256sum -c sf1-port-*-linux-x86_64.tar.gz.sha256
   ```
   - [ ] Prints `OK`.
3. Extract it to a folder of your own, for example `~/Games/sf1-port`:
   ```bash
   mkdir -p ~/Games && tar -xzf ~/Downloads/sf1-port-*-linux-x86_64.tar.gz -C ~/Games
   ```
4. Copy your ROM files into `~/.local/share/sf1-port/roms/sf`. That folder is kept when you replace the package. `QUICKSTART.txt` gives the other places it looks.
   - Or skip this step: when the game can't find the set it shows **ROM SET NOT FOUND**, and **BROWSE FOLDER** there lets you pick the folder or `sf.zip` with the pad. That's worth checking too.

## Launch

5. From a terminal *outside* the game folder (for example `cd ~`), run the game by its full path:
   ```bash
   ~/Games/sf1-port-*/sf-game --version
   ```
   - [ ] It prints the version and revision. These should match the workflow run's commit.
6. Run it without `--version`.
   - [ ] The window opens and the title screen draws, with art and shaders loaded.
   - [ ] `~/.local/share/sf1-port/sf-game.log` exists and has no errors. Note any `pads:` lines.

## Window and video

7. - [ ] Windowed mode draws cleanly.
   - [ ] Fullscreen works, and switching back works.
   - [ ] **Settings → Video:** try a different look (filter or shader), then go back to the default.

## Sound

8. - [ ] The menu sounds and title music play through the Deck's speakers.
   - [ ] The announcer voice plays (from the voice pack) when a fight starts.

## Controls

9. Use the Deck's built-in controls, with Steam's **Gamepad** action set. The Desktop action set turns them into arrow keys and Enter: the menus move, but a fight gets no moves and the Settings tabs don't switch (found 2026-12-14). Launch through Steam, press the Steam button, open the game's controller settings, and switch the action set to Gamepad.
   - [ ] The menus move with the d-pad and stick.
   - [ ] In a fight, P1 moves, jumps, crouches and uses all six attacks (the four face buttons plus the bumpers or triggers, as bound).
   - [ ] Start pauses, and the pause menu works.
   - [ ] **Settings → Controls** shows `P1 DEVICE` as AUTO, picking the Deck's pad. Note what it shows; this ties in with #336 and #343.
   - [ ] If you have a USB or Bluetooth pad, plug it in for P2 and check that it drives P2.

## A full fight

10. With the ROM set found:
    - [ ] Arcade: play a full fight to the end of a round or the match. The game keeps its speed, with no stutter or drift in the sound.
    - [ ] Versus or Training: one fight with the second side.

## Settings survive an update

11. Change two settings (for example the volume and a control binding), then quit.
12. Extract the same archive again into a new folder, and launch from there:
    ```bash
    mkdir -p ~/Games2 && tar -xzf ~/Downloads/sf1-port-*-linux-x86_64.tar.gz -C ~/Games2 && ~/Games2/sf1-port-*/sf-game
    ```
    - [ ] Both settings are kept. They live in `~/.local/share/sf1-port`, not in the game folder.

## Report back

For each failed item, note what you saw. Also note:
- the Deck's SteamOS version (**Settings → System**);
- whether it ran under X11 or Wayland: Desktop Mode is X11 unless you changed it.

Not covered here, and still to do:
- a non-Deck desktop Linux system (recorded on #131 as not covered);
- Internet room codes from the Deck (#129).
