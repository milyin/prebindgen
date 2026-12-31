"""Check that a brief sibling burst excludes the complete series."""
from contextlib import redirect_stdout
import csv
from io import StringIO
from pathlib import Path
import tempfile
import unittest

import intervals


class IntervalTest(unittest.TestCase):
    def test_quiet_average_hides_busy_text_group(self):
        scheduled = [fields for _, fields in intervals.clients.schedule("heap") if fields[1] == 0]
        text = next(i for i, fields in enumerate(scheduled) if fields[2] == 1)
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            for busy_ticks, expected in ((9, (True, True)), (10, (True, False)), (32, (True, False))):
                with self.subTest(busy_ticks=busy_ticks):
                    with (folder / "host.csv").open("w") as f:
                        writer = csv.writer(f)
                        writer.writerow(["utc", "cpu3", "cpu3_idle", "cpu7", "cpu7_idle"])
                        for i in range(33):
                            writer.writerow([f"{i:02d}", 100 * i, 0, 100 * i,
                                             100 * i - busy_ticks * (i > text)])
                    _, _, whole, groups = intervals.activity(folder, 3, "heap")
                    self.assertEqual(groups[text], (scheduled[text][0], 1, 100, busy_ticks))
                    self.assertEqual(whole, (3200, busy_ticks))
                    self.assertEqual(intervals.eligibility(whole, groups), expected)

    def test_invalid_ticks(self):
        for last in ((90, 50), (100, 50), (110, 40), (110, 61)):
            with self.subTest(last=last), self.assertRaises(AssertionError):
                intervals.delta((100, 50), last)

    def test_historical_round_and_association(self):
        folder = intervals.HISTORICAL / "119"
        dest, cpu, meta = list(intervals.previous_attempts(folder, "control"))[1]
        _, series, groups, _, samples = intervals.evidence(dest, cpu, "control", meta)
        self.assertIn((12, 0, 89, 27), groups)
        self.assertEqual(intervals.eligibility(series, groups), (True, False))
        self.assertTrue(intervals.excess_repeat(samples, 12))
        with redirect_stdout(StringIO()) as output:
            intervals.replay(intervals.HISTORICAL, historical=True)
        self.assertIn("10/13 busy groups and 12/115 quiet groups", output.getvalue())
        self.assertEqual(output.getvalue().count("inconclusive ("), 8)

    def test_second_series_required(self):
        self.assertEqual(intervals.summarize([("1", {})], (3, 16, 0)), "fewer than two (1)")


if __name__ == "__main__":
    unittest.main()
