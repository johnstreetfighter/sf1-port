# Rebuilding the ROM is a non-goal

Unlike classic matching decomps, sf1-decomp does not aim to rebuild the original ROMs byte for byte. It promises readable, idiomatic Rust that runs on modern platforms and matches the reference version's behaviour (gameplay, visual and audio fidelity against the comparison baseline). Matching would pin the source to 68000 and Z80 code shape and block the idiomatic restructuring that portability and extension need.
