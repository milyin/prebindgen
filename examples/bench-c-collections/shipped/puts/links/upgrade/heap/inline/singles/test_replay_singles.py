"""Regression checks for the legacy writer listings from the two fresh builds."""
from hashlib import sha256
import unittest

from replay_singles import HERE, check_writer


# The review rebuilds moved the panic message to 0x7a9b and 0x7b3d respectively.
RELOCATED = {
    106: "  145df +08f  488d3db534ffff         lea    -0xcb4b(%rip),%rdi        # 7a9b <GCC_except_table386+0x583>",
    119: "  145ef +08f  488d3d4735ffff         lea    -0xcab9(%rip),%rdi        # 7b3d <GCC_except_table386+0x625>",
}


def changed(prior, offset, replacement):
    # Recompute the digest even for invalid changes so the instruction checks
    # must catch them independently of the listing hash.
    lines = (prior / "legacy.txt").read_text().splitlines()
    index, = [i for i, line in enumerate(lines) if f" {offset} " in line]
    lines[index] = replacement
    return dict(writer_changes={str(index + 1): replacement},
                writer_sha256=sha256(("\n".join(lines) + "\n").encode()).hexdigest())


class WriterReplay(unittest.TestCase):
    def test_panic_message_relocation(self):
        for length, line in RELOCATED.items():
            with self.subTest(length=length):
                prior = HERE.parent / "results" / str(length)
                record = changed(prior, "+08f", line)
                check_writer(record, "legacy", prior)
                record["writer_sha256"] = "0" * 64
                with self.assertRaises(AssertionError):
                    check_writer(record, "legacy", prior)

    def test_only_displacement_can_change(self):
        prior = HERE.parent / "results/106"
        for old, new in (("+08f", "+090"), ("lea", "mov"), ("%rdi", "%rax"),
                         ("488d3d", "488d05"), ("7a9b", "7a9c"), ("-0xcb4b", "-0xcb4c")):
            with self.subTest(field=old), self.assertRaises(AssertionError):
                check_writer(changed(prior, "+08f", RELOCATED[106].replace(old, new)), "legacy", prior)

    def test_reject_hot_clone_call_change(self):
        prior = HERE.parent / "results/106"
        # Change the RIP-relative call in the text clone loop.
        line, = [s for s in (prior / "legacy.txt").read_text().splitlines() if " +110 " in s]
        modified = line.replace("ff1512cc0300", "ff1513cc0300").replace("0x3cc12", "0x3cc13")
        self.assertNotEqual(line, modified)
        with self.assertRaises(AssertionError):
            check_writer(changed(prior, "+110", modified), "legacy", prior)
