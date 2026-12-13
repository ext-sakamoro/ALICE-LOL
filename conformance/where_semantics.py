#!/usr/bin/env python3
"""The measured semantics of a filtered count (TASK.md "Filtered count"), read by ref_impl.py.

The law, the requests and the extra x-metric lines are the three text blocks of that section.
The measured text is, per request, `<request> -> <answer line>\\n`, then per extra line
`<line> -> reads|law error\\n`; its SHA-256 is the pin `audit filtered count`, which
alice-lol/src/law_input.rs records in AUDIT_WHERE_SEMANTICS_PINS. This reader computes it on
its own (not from the Rust code) and compares.

    python3 conformance/where_semantics.py           print the digest
    python3 conformance/where_semantics.py --check   fail unless it equals the recorded pin

Fails when a block is missing, when fewer requests or lines than the section needs were
measured, or when the recorded pin is all zero.
"""
import hashlib
import json
import struct
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "conformance"))
import ref_impl  # noqa: E402

TASK = ROOT / "conformance" / "TASK.md"
RUST = ROOT / "alice-lol" / "src" / "law_input.rs"
PIN_NAME = "audit filtered count"


def probe_blocks(task_text):
    sec = task_text.split("#### Filtered count\n", 1)
    if len(sec) != 2:
        raise SystemExit(f"{TASK}: no section `Filtered count`")
    body = re.split(r"\n#{2,4} ", sec[1], maxsplit=1)[0]
    blocks = re.findall(r"```text\n(.*?)```", body, re.S)
    if len(blocks) != 3:
        raise SystemExit(f"{TASK}: the filtered count section has {len(blocks)} text blocks, not 3")
    law, requests, extra = blocks[0], blocks[1].splitlines(), blocks[2].splitlines()
    if len(requests) < 8 or len(extra) < 8:
        raise SystemExit(f"{TASK}: {len(requests)} requests and {len(extra)} lines (compared too few)")
    return law, requests, extra


def answer_line(out):
    subject = "null" if out["subject"] is None else json.dumps(out["subject"], ensure_ascii=False)
    return f'{{"outputs": {{"verdict": "{out["verdict"]}", "subject": {subject}}}}}'


def read_law(text, d):
    Path(d, "where_semantics.law").write_text(text, encoding="utf-8")
    return ref_impl.read_audit_law("where_semantics")


def measured_text(law, requests, extra):
    out = []
    with tempfile.TemporaryDirectory() as d:
        os.environ["LOL_LAW_DIR"] = d
        rule = ref_impl.generic_audit(read_law(law, d))
        for r in requests:
            out.append(f"{r} -> {answer_line(rule(json.loads(r)))}\n")
        for line in extra:
            try:
                read_law(law.replace("begin audit\n", f"{line}\nbegin audit\n", 1), d)
                verdict = "reads"
            except ValueError:
                verdict = "law error"
            out.append(f"{line} -> {verdict}\n")
    return "".join(out)


def digest():
    return hashlib.sha256(measured_text(*probe_blocks(TASK.read_text(encoding="utf-8"))).encode()).digest()


# ---- the audit identifier, written from the encoding described in alice-lol/src/law_id.rs
# (domain, kind, semantics, then typed values), for the cases of the where oracle; it does not
# call the Rust code
LAW_ID_DOMAIN = b"alice-zip/law-id/v1"
AUDIT_LAW_KIND = b"lol.law.audit"
LAW_ID_RS = ROOT / "alice-lol" / "src" / "law_id.rs"


def rust_hex(src, name):
    m = re.search(r"pub const " + name + r": \[u8; 32\] =\s*(?:crate::law_id::)?hex32\(\s*\"([0-9a-f]{64})\"", src)
    if not m:
        raise SystemExit(f"no constant {name}")
    return bytes.fromhex(m.group(1))


def lp(b):
    return len(b).to_bytes(8, "little") + b


class Ids:
    def __init__(self, semantics):
        self.h = hashlib.sha256(LAW_ID_DOMAIN + lp(AUDIT_LAW_KIND) + semantics)

    def str(self, s):
        self.h.update(b"\x05" + lp(s.encode()))
        return self

    def bytes(self, b):
        self.h.update(b"\x01" + lp(b))
        return self

    def u32(self, v):
        self.h.update(b"\x02" + v.to_bytes(4, "little"))
        return self

    def u64(self, v):
        self.h.update(b"\x03" + v.to_bytes(8, "little"))
        return self

    def f64(self, v):
        self.h.update(b"\x04" + struct.pack("<d", v))
        return self


def fold(pins):
    h = hashlib.sha256(LAW_ID_DOMAIN + b"lol.semantics")
    for name, pin in pins:
        h.update(lp(name.encode()) + pin)
    return h.digest()


def where_semantics_id():
    return fold([(PIN_NAME, digest())])


def audit_id(name, expects, inputs, metrics, series=(), where_first=False):
    """an audit law of `expect <m> == <v>` clauses, typed inputs (name, canonical type),
    metrics (name, normal text) and series (name, normal text); the where fold is written
    when a metric is a filtered count (after the series, or before them with where_first,
    the swapped order the oracle must tell apart)"""
    lol = rust_hex(LAW_ID_RS.read_text(encoding="utf-8"), "LOL_SEMANTICS_ID")
    series_id = rust_hex(RUST.read_text(encoding="utf-8"), "AUDIT_SERIES_SEMANTICS_ID")
    e = Ids(lol).str(name).u64(len(expects))
    for m, v in expects:
        e.u32(1).str(m).f64(float(v)).f64(0.0)
    for n, ty in sorted(inputs):
        e.u32(3).str(n).str(ty)
    for n, text in sorted(metrics):
        e.u32(4).str(n).str(text)
    filtered = any(ref_impl.parse_filtered(text) for _, text in metrics)

    def fold_where():
        if filtered:
            e.u32(8).bytes(where_semantics_id())

    if where_first:
        fold_where()
    if series:
        e.u32(6).bytes(series_id).u64(len(series))
        for n, text in sorted(series):
            e.u32(7).str(n).str(text)
    if not where_first:
        fold_where()
    return e.h.hexdigest()


ORACLE_CASES = {
    "where": ("w", [("m", 1)], [("b", "list of record(kind: text, tag: optional text)")],
              [("m", 'count(b where kind == "own" and tag absent)')], ()),
    "nowhere": ("w", [("m", 2)], [("nowhere", "list of text")], [("m", "count(nowhere)")], ()),
    "series_where": ("w", [("m", 1)], [("b", "list of record(kind: text)"), ("l", "list of number")],
                     [("m", 'count(b where kind == "own")')], [("x", "flashes_above(l,60,0.1,0.8,3)")]),
}


def recorded_pin():
    src = RUST.read_text(encoding="utf-8")
    m = re.search(r'"' + re.escape(PIN_NAME) + r'",\s*crate::law_id::hex32\(\s*"([0-9a-f]{64})"', src)
    if not m:
        raise SystemExit(f"{RUST}: no pin `{PIN_NAME}` in AUDIT_WHERE_SEMANTICS_PINS")
    return bytes.fromhex(m.group(1))


def main():
    got = digest()
    if "--ids" in sys.argv[1:]:
        print("AUDIT_WHERE_SEMANTICS_ID", where_semantics_id().hex())
        for k, c in ORACLE_CASES.items():
            print(k, audit_id(*c))
        print("series_where swapped", audit_id(*ORACLE_CASES["series_where"], where_first=True))
        return 0
    if "--check" not in sys.argv[1:]:
        print(got.hex())
        return 0
    pin = recorded_pin()
    if pin == bytes(32):
        print(f"the pin is all zero (not recorded); this reader measures {got.hex()}", file=sys.stderr)
        return 1
    if pin != got:
        print(f"the pin is {pin.hex()}, this reader measures {got.hex()}", file=sys.stderr)
        return 1
    print(f"audit filtered count: {got.hex()} (equal to the recorded pin)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
