#!/usr/bin/env python3
"""The v2 identifiers of the rule laws under laws/ (any depth), from scripts/law_rules.py (not from the Rust code).

A delta (`.delta`, an edition written as operations on the one it supersedes) is recorded with the
identifier and the SHA-256 of its resolved text. alice-lol's tests compare `rule_law_from_file(..).law_id()`
(and, for a delta, `resolve_delta`) with the values this writes to
alice-lol/tests/data/rule_law_ids_v2.txt, so the expected values come from a second
implementation of the identifier. The semantics identifiers the laws are hashed under are read
from the definitions of `RULE_SEMANTICS_ID` and `TABLE_SEMANTICS_ID` in alice-lol/src/rule_law.rs
(the value written there; the fold that gives it is checked by the Rust oracles) and written to
the file's header, which the Rust test compares with the constants.

    python3 scripts/rule_law_ids.py            write the file
    python3 scripts/rule_law_ids.py --check    fail when the file is not what this writes
    python3 scripts/rule_law_ids.py --self-test

Fails when no rule law is found (the check compared nothing).
"""
from __future__ import annotations

import hashlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import law_rules  # noqa: E402

OUT = ROOT / "alice-lol" / "tests" / "data" / "rule_law_ids_v2.txt"
RUST = ROOT / "alice-lol" / "src" / "rule_law.rs"
TASK = ROOT / "conformance" / "TASK.md"
ZERO = bytes(32)


def arithmetic_probe(task_text: str) -> tuple[str, list[str]]:
    """The law and the requests of TASK.md "The measured arithmetic semantics" (its two text blocks)"""
    sec = task_text.split("### The measured arithmetic semantics\n", 1)
    if len(sec) != 2:
        raise SystemExit(f"{TASK}: no section `The measured arithmetic semantics`")
    blocks = re.findall(r"```text\n(.*?)```", sec[1].split("\n### ", 1)[0], re.S)
    if len(blocks) != 2:
        raise SystemExit(f"{TASK}: the measured arithmetic semantics has {len(blocks)} text blocks, not 2")
    requests = blocks[1].splitlines()
    if len(requests) < 9:
        raise SystemExit(f"{TASK}: {len(requests)} probe requests (compared too few)")
    return blocks[0], requests


def check_arithmetic_pin(rust_src: str, task_text: str) -> str | None:
    """None when this reader's measured digest equals the pin recorded in rule_law.rs, else why"""
    pin = semantics(rust_src)["pins"]["arithmetic"][1]
    law, requests = arithmetic_probe(task_text)
    got = law_rules.measured_digest(law, requests)
    if pin == ZERO:
        return f"ARITHMETIC_SEMANTICS_PINS is all zero (not recorded); this reader measures {got.hex()}"
    if got != pin:
        return f"ARITHMETIC_SEMANTICS_PINS is {pin.hex()}, this reader measures {got.hex()}"
    return None


HEADER = ("# v2 identifiers of the rule laws under laws/ (alice_zip::law_id layout), written by\n"
          "# scripts/rule_law_ids.py from scripts/law_rules.py: do not edit\n")


def semantics(rust_src: str) -> dict[str, bytes]:
    out = {}
    for key, name in (("rule", "RULE_SEMANTICS_ID"), ("table", "TABLE_SEMANTICS_ID"),
                      ("money_rule", "MONEY_SEMANTICS_ID"), ("money_table", "MONEY_TABLE_SEMANTICS_ID"),
                      ("statute", "STATUTE_SEMANTICS_ID"), ("procedure", "PROCEDURE_SEMANTICS_ID"),
                      ("contract", "CONTRACT_SEMANTICS_ID"), ("memory", "MEMORY_SEMANTICS_ID"),
                      ("sequence", "SEQUENCE_SEMANTICS_ID")):
        m = re.search(rf"pub const {name}: \[u8; 32\] =\s*hex32\(\"([0-9a-f]{{64}})\"\);", rust_src)
        if not m:
            raise SystemExit(f"{RUST}: no `pub const {name}: [u8; 32] = hex32(\"<64 hex>\");`")
        out[key] = bytes.fromhex(m.group(1))
    # the measured pins the composed semantics folds (law_rules.composed_semantics)
    pins = {}
    for key, name in (("money", "MONEY_SEMANTICS_PINS"), ("arithmetic", "ARITHMETIC_SEMANTICS_PINS"),
                      ("table", "TABLE_SEMANTICS_PINS"), ("procedure", "PROCEDURE_SEMANTICS_PINS"),
                      ("memory", "MEMORY_SEMANTICS_PINS"), ("contract", "CONTRACT_SEMANTICS_PINS")):
        m = re.search(rf"pub const {name}: &\[\(&str, \[u8; 32\]\)\] = &\[\s*\(\s*\"([^\"]+)\",\s*"
                      rf"hex32\(\"([0-9a-f]{{64}})\"\)", rust_src)
        if not m:
            raise SystemExit(f"{RUST}: no first pin of `{name}`")
        pins[key] = (m.group(1), bytes.fromhex(m.group(2)))
    for f, label in (("money", "rule money (MONEY_SEMANTICS_ID)"),
                     ("arithmetic", "rule arithmetic (ARITHMETIC_SEMANTICS_ID)")):
        pins[f] = pins[f] + (label,)
    out["pins"] = pins
    return out


def render(root: Path, sem: dict[str, bytes]) -> str:
    rows = []
    resolved = {}  # law id -> resolved text of each edition, for the deltas that supersede it
    laws = [(p, p.read_text(encoding="utf-8")) for p in sorted(root.glob("laws/**/*.law"))]
    laws = [(p, t) for p, t in laws if law_rules.rule_kind(t) is not None]
    # a law with money is read with the currency table its `currencies` line names
    tables = {}
    for _, t in laws:
        if "\ncurrencies " not in "\n" + t:
            law = law_rules.parse(t, sem)
            if law["kind"] == "table":
                tables[law_rules.law_id(law, sem).hex()] = law
    for path, text in laws:
        cid = next((ln.split()[1] for ln in text.splitlines() if ln.split()[:1] == ["currencies"]), None)
        if cid is not None and cid not in tables:
            raise SystemExit(f"{path.relative_to(root)}: its currency table {cid[:12]}… is not under laws/")
        law = law_rules.parse(text, sem, currencies=tables.get(cid))
        lid = law_rules.law_id(law, sem)
        rows.append(f"{path.relative_to(root).as_posix()} {law['kind']} {lid.hex()}")
        if law["edition"] is not None:
            resolved[lid] = law_rules.resolved_text(text, sem)
    # a delta is the resolved text over its predecessor; a chain resolves in its own order
    pending = {p: p.read_text(encoding="utf-8") for p in sorted(root.glob("laws/**/*.delta"))}
    while pending:
        ready = [p for p, t in pending.items()
                 if (sup := law_rules._edition(law_rules._lines(t), None, "table")[0]) and sup["supersedes"] in resolved]
        if not ready:
            raise SystemExit(f"{sorted(pending)[0]}: its `supersedes` names no edition under laws/")
        for path in ready:
            delta = pending.pop(path)
            ed = law_rules._edition(law_rules._lines(delta), None, "table")[0]
            text, _changes = law_rules.resolve(resolved[ed["supersedes"]], delta, sem)
            law = law_rules.parse(text, sem)
            lid = law_rules.law_id(law, sem)
            resolved[lid] = text
            digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
            rows.append(f"{path.relative_to(root).as_posix()} {law['kind']} {lid.hex()} {digest}")
    rows.sort()
    if not rows:
        raise SystemExit("no rule law under laws/ (compared nothing)")
    head = "".join(f"semantics {k} {v.hex()}\n" for k, v in sorted(sem.items()) if isinstance(v, bytes))
    return HEADER + head + "".join(r + "\n" for r in rows)


def self_test() -> int:
    sem = {"rule": bytes(32), "table": bytes([1]) * 32}
    base = "kind predicate\nx-input s text\nrequire short: len(s) <= 3\nexample {\"s\": \"ab\"}\n"
    same = "law for people\n# a comment\nkind predicate\nx-input s   text\nrequire short:   len(s) <= 3\nexample {\"s\": \"a\"}\n"
    cases = [
        ("layout, comments, people lines and the example are not part of the id", base, same, True),
        ("a changed bound changes the id", base, base.replace("<= 3", "<= 4"), False),
        ("a renamed label changes the id", base, base.replace("short:", "small:"), False),
        ("the kind's semantics is part of the id", base, None, False),
    ]
    bad = 0
    for name, a, b, equal in cases:
        ia = law_rules.law_id(law_rules.parse(a), sem)
        ib = law_rules.law_id(law_rules.parse(a), {"rule": bytes([2]) * 32, "table": sem["table"]}) if b is None \
            else law_rules.law_id(law_rules.parse(b), sem)
        if (ia == ib) != equal:
            print(f"FAIL {name}")
            bad += 1
    # the layout of the v2 encoding, against a value written out by hand from alice_zip::law_id
    import hashlib
    want = hashlib.sha256(
        (15).to_bytes(8, "big") + b"alice-law-id/v2" + (4).to_bytes(8, "big") + b"kind" + bytes(32)
        + b"\x05" + (1).to_bytes(8, "big") + b"a" + b"\x02" + (7).to_bytes(4, "big")
        + b"\x03" + (9).to_bytes(8, "big") + b"\x01" + (2).to_bytes(8, "big") + b"\x00\xff").digest()
    got = law_rules._LawId(b"kind", bytes(32)).text("a").u32(7).u64(9).raw(b"\x00\xff").finish()
    if got != want:
        print("FAIL the v2 byte layout")
        bad += 1
    total = len(cases) + 1
    print(f"self-test: {total - bad}/{total} pass")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    text = render(ROOT, semantics(RUST.read_text(encoding="utf-8")))
    n = sum(1 for ln in text.splitlines() if ln and not ln.startswith(("#", "semantics ")))
    if argv == ["--check"]:
        why = check_arithmetic_pin(RUST.read_text(encoding="utf-8"), TASK.read_text(encoding="utf-8"))
        if why:
            print(f"error: {why}", file=sys.stderr)
            return 1
        print("rule_law_ids: the arithmetic pin equals this reader's measurement")
        current = OUT.read_text(encoding="utf-8") if OUT.is_file() else ""
        if current != text:
            print(f"error: {OUT.relative_to(ROOT)} is not what scripts/rule_law_ids.py writes; run it", file=sys.stderr)
            return 1
        print(f"rule_law_ids: {n} rule law(s) compared, file up to date")
        return 0
    if argv:
        print(__doc__, file=sys.stderr)
        return 2
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print(f"rule_law_ids: wrote {n} rule law(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
