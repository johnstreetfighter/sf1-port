//! What the main program costs, in 68000 cycles, where its time can be seen:
//! the vblank handler, up to its write of the sound latch, and the time from
//! power-on to the first vblank. Each cost is the sum of the original
//! instructions its path stands for. The pinned MAME reproduces them exactly,
//! and the sound latch's write times are compared with it.

/// The vblank handler ([`crate::scheduler::vblank`]).
pub mod vblank {
    /// The handler's entry: the registers saved (128) and the frame byte
    /// counted (16).
    pub const ENTRY: u32 = 128 + 16;
    /// Each coin input's call of the debounce (its address, its mask, the
    /// call), before the debounce's own cycles.
    pub const COIN_CALL: u32 = 36;
    /// The skip test, not taken.
    pub const SKIP_TEST: u32 = 32;
    /// The palette request's test (12), then its branch: past the load (10),
    /// or into it (12, and the call 18).
    pub const REQUEST_TEST: u32 = 12;
    pub const NO_REQUEST: u32 = 10;
    pub const REQUEST_CALL: u32 = 12 + 18;
    /// One palette load to its port read: the set-up (66), the registers saved
    /// and the count loaded (32), 128 long moves (26 and the index's add, 4)
    /// in a loop that branches 127 times (10) and falls out once (14), and the
    /// registers restored (28).
    pub const PALETTE_COPY: u32 = 66 + 32 + 128 * 30 + 127 * 10 + 14 + 28;
    /// The palette read when bit 6 is high: the read 12, the mask 8, the
    /// branch not taken 8, the return 16.
    pub const PALETTE_READ: u32 = 12 + 8 + 8 + 16;
    /// The Freeze read when the switch is off: the read 12, the mask 8, the
    /// branch not taken 8.
    pub const FREEZE_READ: u32 = 12 + 8 + 8;
    /// The IN1 copy (24) and the mode test (16), then in a game the branch not
    /// taken and a dead load (24), else the branch taken (10).
    pub const IN1_COPY: u32 = 24 + 16;
    pub const IN_GAME: u32 = 24;
    pub const NOT_IN_GAME: u32 = 10;
    /// From the latch block's start (0x3b122) to the write's bus cycle, as the
    /// reference's write tap logs it: the block's instructions (58) and the
    /// move's write (measured, 14).
    pub const WRITE_OFFSET: u32 = 58 + 14;
    /// After the write: the rest of the move (2), the free-word test (8), its
    /// branch: past the queue's step when the queue was empty (10), or into it
    /// when a command went (12).
    pub const AFTER_WRITE: u32 = 2 + 8;
    pub const NOTHING_SENT: u32 = 10;
    pub const SOMETHING_SENT: u32 = 12;
    /// A command sent: its word freed (26), the index advanced (4 + 8), and
    /// the index stored (16); between them the wrap's branch, taken inside the
    /// ring, or not taken at its end, where the index is cleared.
    pub const SENT: u32 = 26 + 4 + 8 + 16;
    pub const INSIDE_THE_RING: u32 = 10;
    pub const RING_END: u32 = 8 + 4;
    /// The flags and the frame word (16 + 16 + 24) and the slot loop's set-up
    /// (8 + 4 + 8).
    pub const FLAGS: u32 = 16 + 16 + 24 + 8 + 4 + 8;
    /// Per slot: the state's test, then its branch, taken for a slot that does
    /// not sleep, or not taken, with the count's subtract.
    pub const SLOT_TEST: u32 = 18;
    pub const SLOT_AWAKE: u32 = 10;
    pub const SLOT_ASLEEP: u32 = 12 + 18;
    /// The count's branch, taken while the slot sleeps on, or not taken, with
    /// the state's write.
    pub const SLEEPS_ON: u32 = 10;
    pub const WOKEN: u32 = 12 + 18;
    /// The slot offset's add (8) and the loop's branch: back, or out after the
    /// last slot.
    pub const NEXT_SLOT: u32 = 8 + 10;
    pub const LAST_SLOT: u32 = 8 + 14;
    /// The registers restored (132), `rte` (20), and the entry of a level-1
    /// interrupt already pending (MAME's standard 44).
    pub const EXIT: u32 = 132 + 20 + 44;
}

/// The vblank's button latches ([`crate::inputs::buttons`]).
pub mod buttons {
    /// The scene mode's tests to the latches: player 1's (2), player 2's (1),
    /// or out for any scene that is not a fight; and to the game mode's tests
    /// for the two fight scenes. Each test is 16 and its branch 10 taken, 12
    /// not.
    pub const SCENE_P1: u32 = 26;
    pub const SCENE_P2: u32 = 54;
    pub const SCENE_ROUND: u32 = 82;
    pub const SCENE_FIGHT: u32 = 112;
    pub const SCENE_OTHER: u32 = 110;
    /// The game mode's tests, on top of the scene's.
    pub const MODE_BOTH: u32 = 26;
    pub const MODE_P1: u32 = 54;
    pub const MODE_P2: u32 = 82;
    pub const MODE_OTHER: u32 = 94;
    /// The jump out after player 1's latches alone or both players'.
    pub const P1_END: u32 = 10;
    /// A latch's call (18) and the read of its buttons (52), then the heavy
    /// button's branch: not held (10), or held and counted in (20).
    pub const LATCH_READ: u32 = 18 + 52;
    pub const HEAVY_UP: u32 = 10;
    pub const HEAVY_DOWN: u32 = 20;
    /// The latch's own work, whatever it does: the buttons masked and merged
    /// and the latch tested.
    pub const LATCH_TEST: u32 = 4 + 8 + 4 + 16;

    /// A latch's shift of the port's buttons: the punches', and the kicks'.
    pub const PUNCH_SHIFT: u32 = 14;
    pub const KICK_SHIFT: u32 = 18;
    /// The jump past the other player's entry that player 1's latches make
    /// with the heavy button held.
    pub const P1_JUMP: u32 = 10;
    pub const P2_JUMP: u32 = 0;
    /// Then by what the latch did, the return's 16 included: nothing held.
    pub const IDLE: u32 = 10 + 4 + 10 + 16;
    /// The first frame of a press.
    pub const PRESSED: u32 = 10 + 4 + 8 + 16 + 12 + 10 + 16;
    /// Still held: the tests around the two paths below, and the return.
    pub const HELD: u32 = 12 + 4 + 12 + 12 + 16;
    /// The frame counted, or not at the count's end.
    pub const COUNTED: u32 = 16 + 12 + 16;
    pub const NOT_COUNTED: u32 = 16 + 10;
    /// A stronger button kept, or none.
    pub const STRONGER: u32 = 12 + 12 + 10;
    pub const NOT_STRONGER: u32 = 10;
    /// Released: the tests, the latch's clear and the return.
    pub const RELEASED: u32 = 12 + 4 + 10 + 4 + 3 * 12 + 16;
    /// The strength given to the player, or not.
    pub const GIVEN: u32 = 16 + 12 + 12 + 4 + 4 + 14 + 12;
    pub const NOT_GIVEN: u32 = 16 + 10;
}

/// The vblank's coin debounce ([`crate::inputs::coins`]).
pub mod coins {
    /// The input read and masked, and the branch taken for a coin held (10)
    /// or not taken for none (12).
    pub const INPUT_HELD: u32 = 12 + 4 + 10;
    pub const INPUT_RELEASED: u32 = 12 + 4 + 12;
    /// A held coin: the limit's test (16), then the frame counted (10 + 16) or
    /// not (12), and the return (16).
    pub const HOLD_COUNTED: u32 = 16 + 10 + 16 + 16;
    pub const HOLD_JAMMED: u32 = 16 + 12 + 16;
    /// No coin: whether one was held (20), and out when not (12 + 16).
    pub const NOTHING_HELD: u32 = 20 + 12 + 16;
    /// A coin released: whether it was held (20 + 10), the limit's test (16),
    /// its branch to the end when jammed (10) or not (12), the length's test
    /// (16) with its branch past the coin (10) or into it (12, and the coin's
    /// add 20); then the count cleared and the return (16 + 16).
    pub const RELEASE_TEST: u32 = 20 + 10 + 16;
    pub const RELEASE_JAMMED: u32 = 10;
    pub const RELEASE_REFUSED: u32 = 12 + 16 + 10;
    pub const RELEASE_COIN: u32 = 12 + 16 + 12 + 20;
    pub const RELEASE_END: u32 = 16 + 16;
}

/// From power-on: the reset path, and the service mode's RAM test.
pub mod power_on {
    /// 68000 cycles from power-on (`t = 0`) through the reset path and the
    /// pending vblank's exception entry to the handler's first fetch
    /// (0x3b052):
    /// - the reset vector's fetch to 0x3b000: 24 + 2 = 26
    /// - the register set-up (48), the 6,144 long clears (122,880) and their
    ///   loop (61,444), 0x3b000..0x3b01c: 184,372
    /// - the self-test switch's test, 0x3b01e..0x3b028: 30
    /// - the coinage's decode (0x3b2e4): 176
    /// - the sound queue's set-up (0x3b77a): 1,114
    /// - slot 0's spawn (0x3b20a): 488
    /// - the interrupts opened (12), the branch to the scheduler (10), and the
    ///   level-6 autovectored exception's entry (44 and 3 of E-clock sync): 69
    ///
    /// Total: 186,275 cycles from power-on (186,272 before the 3-cycle E-clock
    /// alignment), which holds frame 1's vblank across `1 / 60 s`
    /// (`133,333 1/3` cycles) until 0x3b04a. Adding vblank 1's 682 handler
    /// cycles places frame 1's 0x27 latch write at 186,957 cycles from
    /// power-on (`0.023369625 s`).
    pub const RESET_TO_VBLANK1_CYCLES: u32 = 26 + 184_372 + 30 + 176 + 1_114 + 488 + 69;

    /// 68000 cycles from power-on to the end of the test:
    /// - the reset vector's fetch to 0x3b000: 24 + 2 = 26
    /// - the reset's register set-up and its clear, 0x3b000..0x3b01c: 184,372
    /// - the self-test switch's test and the jump, 0x3b01e..0x3b030: 44
    /// - the layers off, 0x4834e..0x48358: 88
    /// - the work RAM's test, 0x48358..0x483aa: 1,507,502
    /// - the text layer's, from 0x483aa: 188,590
    /// - the work RAM's clear (8,192 longs), 0x483ba..0x483c6: 245,776
    /// - the text layer's (2,048 words), 0x483c6..0x483d8: 45,080
    pub const SERVICE_RAM_TEST_END_CYCLES: u64 =
        26 + 184_372 + 44 + 88 + 1_507_502 + 188_590 + 245_776 + 45_080;

    /// The frame the test ends in, at 133,333 1/3 cycles a frame: the 16th.
    pub const SERVICE_RAM_TEST_DONE_FRAME: u32 =
        ((SERVICE_RAM_TEST_END_CYCLES * 3) / 400_000) as u32;

    /// The frames that end during the test, after the one the reset clears in.
    pub const SERVICE_RAM_TEST_FRAMES: u32 = SERVICE_RAM_TEST_DONE_FRAME - 1;

    /// Cycles from the start of the frame the test ends in to the held vblank's
    /// handler (0x3b052). After the test they are the mode's store (16), the
    /// spawn (488), the interrupts opened (12), the jump to the scheduler (12)
    /// and the exception's entry (47): 575.
    pub const SERVICE_RAM_TEST_TO_VBLANK_CYCLES: u32 = ((SERVICE_RAM_TEST_END_CYCLES + 575)
        - (SERVICE_RAM_TEST_DONE_FRAME as u64 * 400_000 / 3))
        as u32;
}
