# Start from sf1-port's translation, copied once

sf1-decomp starts from a one-time copy of sf1-port's translation (the 1987 engine, both sound programs and the MAME comparison tooling, taken from a pinned commit and without the expanded content), and evolves on its own from there with no dependency on sf1-port. That translation already covers every executed instruction and is checked frame by frame against MAME. Lifting it step by step, checking each step, is far cheaper and safer than decompiling the ROM again.

## Considered Options

- **Fresh decompile from the ROM**: cleaner starting structure, but it throws away a fully verified base and starts verification from zero.
- **Depend on sf1-port's crates**: would tie this project to sf1-port's release cadence and to the expanded content this project leaves out.

## Amendment: copy whole, then remove (milestone 0)

The game program turned out to be too entangled with sf1-port's expanded content to strip while copying (its largest file has about 1,250 references to it). So milestone 0 (#4) copies `sf-engine` and `sf-video` whole (#14), proves them against MAME (#15), then removes the expanded content one subsystem at a time (#16 to #20), keeping the comparisons passing, and checks the result (#21). Some of that expanded content contains or derives from Capcom data, so this work happens on a local branch that is never pushed and is squashed into `main` at the end: `main`'s history only ever holds the 1987 game.
