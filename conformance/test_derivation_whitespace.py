#!/usr/bin/env python3
"""A derivation reads as before unless it is a filtered count (TASK.md "Filtered count").

Every `x-metric` line of every law file under laws/ and of every law_text in
conformance/probes.json is read by ref_impl's derivation reader. When the line is not a
filtered count (the second word inside `count(` `)` is not `where`), the expression must be
exactly what the reading before filtered counts gave: the text with every whitespace character
removed, matched by METRIC_RE. Fails when no derivation was compared.
"""
import json
import re
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "conformance"))
import ref_impl  # noqa: E402

LINE = re.compile(r"^x-metric (.*)$")


def old_reading(expr):
    """the reading before filtered counts (whitespace removed, then METRIC_RE)"""
    m = ref_impl.METRIC_RE.match("".join(expr.split()))
    if not m:
        return None
    return ("count", m.group(2)) if m.group(1) else ("set" if m.group(3) else "distinct", m.group(4), m.group(5))


def new_reading(expr):
    filtered = ref_impl.parse_filtered(expr)
    return filtered if filtered else old_reading(expr)


def derivations():
    """(where, expression) for every x-metric line under laws/ and in the probes' law files"""
    out = []
    for path in sorted((ROOT / "laws").rglob("*.law")):
        for line in path.read_text(encoding="utf-8").split("\n"):
            m = LINE.match(line.split("#", 1)[0].rstrip("\r"))
            if m:
                out.append((str(path.relative_to(ROOT)), m.group(1).partition("=")[2]))
    probes = json.loads((ROOT / "conformance" / "probes.json").read_text(encoding="utf-8"))
    for p in probes:
        for line in p.get("law_text", "").split("\n"):
            m = LINE.match(line.split("#", 1)[0].strip())
            if m:
                out.append((f"probe: {p['note']}", m.group(1).partition("=")[2]))
    return out


class DerivationWhitespace(unittest.TestCase):
    def test_other_derivations_read_as_before(self):
        compared = filtered = 0
        for where, expr in derivations():
            try:
                f = ref_impl.parse_filtered(expr)
            except ValueError:
                f = "law error"
            if f:
                filtered += 1
                continue
            compared += 1
            self.assertEqual(new_reading(expr), old_reading(expr), where)
        print(f"derivations read as before: {compared}, filtered counts (not compared): {filtered}")
        self.assertGreater(compared, 0, "no derivation was compared")
        self.assertGreater(filtered, 0, "no filtered count was seen, so the split was not exercised")

    def test_where_inside_a_word_is_not_a_filter(self):
        # `where` is a filter only as the second word: as part of a name it reads as today
        for expr in ("count(bwhere)", "count(b wh ere)", "count(where)", "count( bwhere )"):
            self.assertIsNone(ref_impl.parse_filtered(expr), expr)
            self.assertEqual(new_reading(expr), old_reading(expr), expr)
        self.assertEqual(new_reading("count(b wh ere)"), ("count", "bwhere"))
        # and as the second word it is one
        self.assertEqual(ref_impl.parse_filtered("count(b where t absent)"), ("where", "b", [("t", "absent", None)]))


if __name__ == "__main__":
    unittest.main()
