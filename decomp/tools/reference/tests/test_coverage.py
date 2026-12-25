"""The coverage probe's tap layout and the code walk's control-flow rules (#8)."""

import unittest

import code_map
import coverage
from code_map import Insn, flow_68k, flow_z80


class TapRanges(unittest.TestCase):
    def test_each_cpu_is_tapped_whole_with_its_spin_loops_split_out(self):
        for cpu in coverage.CPUS:
            ranges = coverage.tap_ranges(cpu)
            lo, hi = coverage.TAPS[cpu]
            self.assertEqual(ranges[0][0], lo)
            self.assertEqual(ranges[-1][1], hi)
            for (a, b, _), (c, _, _) in zip(ranges, ranges[1:]):
                self.assertEqual(b + 1, c)
        spins = [r for r in coverage.tap_ranges("audio2") if r[2]]
        self.assertEqual([(a, b) for a, b, _ in spins], [(0x28, 0x2B), (0x38, 0x4B), (0x65, 0x8C)])


class Flow68k(unittest.TestCase):
    def f(self, addr, m, ops=""):
        return flow_68k(Insn(addr, 2, m, ops))

    def test_branches_calls_and_ends(self):
        self.assertEqual(self.f(0x3B04E, "bra", "$3b19a").targets, [0x3B19A])
        self.assertFalse(self.f(0x3B04E, "bra", "$3b19a").falls_through)
        b = self.f(0x3B026, "bne", "$3b030")
        self.assertEqual((b.targets, b.falls_through), ([0x3B030], True))
        d = self.f(0x3B01A, "dbra", "D0, $3b018")
        self.assertEqual((d.targets, d.falls_through), ([0x3B018], True))
        j = self.f(0x3B034, "jsr", "$3b77a.l")
        self.assertEqual((j.targets, j.falls_through), ([0x3B77A], True))
        self.assertFalse(self.f(0x3B286, "jmp", "$3b19a.l").falls_through)
        self.assertFalse(self.f(0x3B214, "rts").falls_through)
        self.assertFalse(self.f(0x3B214, "rte").falls_through)

    def test_btst_is_not_a_branch(self):
        self.assertEqual(self.f(0x3B000, "btst", "#$7, D0").targets, [])

    def test_indirect_jumps_and_traps(self):
        self.assertTrue(self.f(0x3B1F8, "jmp", "(A3)").indirect)
        self.assertTrue(self.f(0x3B1F8, "jsr", "(A0)").falls_through)
        self.assertTrue(self.f(0x3B20E, "trap", "#$0").falls_through)
        self.assertFalse(self.f(0x3B29E, "trap", "#$3").falls_through)

    def test_invalid_opcodes(self):
        for m in ("dc.w", "illegal", "pmove", "pflushn", "fmove"):
            self.assertTrue(self.f(0x3C000, m, "x").invalid, m)
        self.assertFalse(self.f(0x3C000, "pea", "$3c0c4.l").invalid)

    def test_pc_relative_tables(self):
        # The base of ($disp,PC,Xn) is the extension word's address plus disp.
        self.assertEqual(self.f(0x3B438, "move.b", "($16,PC,D0.w), D0").data_refs, (0x3B438 + 2 + 0x16,))
        self.assertEqual(self.f(0x3BF6A, "lea", "($3bfbc,PC), A1").data_refs, (0x3BFBC,))
        self.assertEqual(self.f(0x3B000, "move.b", "($f0,PC,D0.w), D0").data_refs, (0x3B000 + 2 - 0x10,))


class FlowZ80(unittest.TestCase):
    def f(self, m, ops=""):
        return flow_z80(Insn(0x100, 3, m, ops))

    def test_branches_calls_and_ends(self):
        self.assertEqual((self.f("jp", "$0070").targets, self.f("jp", "$0070").falls_through), ([0x70], False))
        self.assertTrue(self.f("jp", "nz,$0070").falls_through)
        self.assertEqual(self.f("jr", "$0009").falls_through, False)
        self.assertTrue(self.f("jr", "nz,$005E").falls_through)
        self.assertEqual(self.f("rst", "$18").targets, [0x18])
        self.assertTrue(self.f("call", "z,$0100").falls_through)
        self.assertFalse(self.f("ret").falls_through)
        self.assertTrue(self.f("ret", "nz").falls_through)
        self.assertFalse(self.f("reti").falls_through)
        self.assertTrue(self.f("jp", "(hl)").indirect)

    def test_pointers_and_data(self):
        self.assertEqual(self.f("ld", "hl,$0675").pointers, (0x675,))
        self.assertEqual(self.f("ld", "a,($0675)").data_refs, (0x675,))
        self.assertEqual(self.f("ld", "hl,$c000").pointers, ())


class Images(unittest.TestCase):
    def test_spans(self):
        self.assertEqual(code_map.SPAN["maincpu"], (0, 0x60000))


class Gaps(unittest.TestCase):
    def test_address_tables(self):
        table = bytes.fromhex("0004 92d6 0004 95b4 0000 0000 0004 95da")
        self.assertEqual(code_map.address_table(table, 0, 16), [0x492D6, 0x495B4, 0x495DA])
        self.assertIsNone(code_map.address_table(table, 0, 6), "not whole longwords")
        self.assertIsNone(code_map.address_table(bytes.fromhex("0004 92d7 0004 95b4"), 0, 8), "odd")
        self.assertIsNone(code_map.address_table(bytes.fromhex("0010 0000 0004 95b4"), 0, 8), "past the ROM")
        self.assertIsNone(code_map.address_table(bytes(8), 0, 8), "all null")

    def test_gaps_of(self):
        owner = {a: a for a in (0, 1, 4, 5, 9)}
        self.assertEqual(code_map.gaps_of(owner, 0, 10), [(2, 4), (6, 9)])

    def test_every_committed_gap_is_decided(self):
        for cpu in code_map.CPUS:
            path = code_map.OUT / f"regions-{cpu}.txt"
            rows = [l.split(maxsplit=3) for l in path.read_text().splitlines() if l and not l.startswith("#")]
            self.assertTrue(rows, cpu)
            for s, e, kind, why in rows:
                self.assertIn(kind, ("code", "data"), (cpu, s))
                self.assertNotIn("undecided", why, f"{cpu} {s}..{e}: decide it in decisions.toml")
                self.assertLess(int(s, 16), int(e, 16))


if __name__ == "__main__":
    unittest.main()
