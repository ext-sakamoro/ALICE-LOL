//! A filtered count (`count(<input> where ...)`) in an audit law: its measured semantics and
//! where that semantics goes in the identifier (conformance/TASK.md "Filtered count").
//!
//! The expected identifiers below are computed outside this crate, by
//! `python3 conformance/where_semantics.py --ids` (an encoder written from the description of
//! the identifier, which does not call the Rust code). Laws without a filtered count keep their
//! identifiers: `law_id_oracle` holds those.

use alice_lol::law_id::{fold_semantics_pins, LOL_SEMANTICS_ID};
use alice_lol::law_input::{
    audit_law_from_file, audit_where_fingerprints, AUDIT_SERIES_SEMANTICS_ID,
    AUDIT_WHERE_PROBE_LAW, AUDIT_WHERE_PROBE_LINES, AUDIT_WHERE_PROBE_REQUESTS,
    AUDIT_WHERE_SEMANTICS_ID, AUDIT_WHERE_SEMANTICS_PINS,
};
use std::fmt::Write as _;

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

fn id(law_text: &str) -> String {
    hex(&audit_law_from_file(law_text)
        .unwrap_or_else(|e| panic!("{e}: {law_text}"))
        .law_id(&LOL_SEMANTICS_ID))
}

/// the three text blocks of TASK.md "Filtered count"
fn task_blocks() -> Vec<String> {
    let task = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../conformance/TASK.md"
    ))
    .expect("TASK.md");
    let section = task
        .split("#### Filtered count\n")
        .nth(1)
        .expect("the section");
    // the section ends at the next heading of any level
    let end = ["\n## ", "\n### ", "\n#### "]
        .iter()
        .filter_map(|h| section.find(h))
        .min()
        .unwrap_or(section.len());
    let section = &section[..end];
    section
        .split("```text\n")
        .skip(1)
        .map(|b| b.split("```").next().expect("a closed block").to_owned())
        .collect()
}

#[test]
fn the_probe_is_the_one_task_md_defines() {
    let b = task_blocks();
    assert_eq!(b.len(), 3, "three text blocks");
    assert_eq!(b[0], AUDIT_WHERE_PROBE_LAW);
    let requests: Vec<&str> = b[1].lines().collect();
    assert_eq!(requests, AUDIT_WHERE_PROBE_REQUESTS);
    let lines: Vec<&str> = b[2].lines().collect();
    assert_eq!(lines, AUDIT_WHERE_PROBE_LINES);
    // a probe of too few cases does not pin every choice
    assert!(AUDIT_WHERE_PROBE_REQUESTS.len() >= 8 && AUDIT_WHERE_PROBE_LINES.len() >= 8);
}

#[test]
fn the_where_semantics_are_their_own_and_measured() {
    let measured = audit_where_fingerprints();
    assert_eq!(measured.len(), AUDIT_WHERE_SEMANTICS_PINS.len());
    for ((name, pinned), (m_name, m)) in AUDIT_WHERE_SEMANTICS_PINS.iter().zip(&measured) {
        assert_eq!(name, m_name);
        assert_eq!(
            hex(m),
            hex(pinned),
            "pin `{name}` is not the measured behaviour"
        );
    }
    assert_ne!(
        AUDIT_WHERE_SEMANTICS_ID, [0; 32],
        "the semantics id is not recorded"
    );
    assert_eq!(
        fold_semantics_pins(AUDIT_WHERE_SEMANTICS_PINS),
        AUDIT_WHERE_SEMANTICS_ID
    );
    assert_ne!(AUDIT_WHERE_SEMANTICS_ID, LOL_SEMANTICS_ID);
    assert_ne!(AUDIT_WHERE_SEMANTICS_ID, AUDIT_SERIES_SEMANTICS_ID);
    // computed outside (where_semantics.py --ids)
    assert_eq!(
        hex(&AUDIT_WHERE_SEMANTICS_ID),
        "3f215dd4b09c78bd88cce6c47f552992988018382d7ed4c12556d222ded3e947"
    );
}

const WHERE_LAW: &str = "law w\nkind audit\nx-input b list of record(kind: text, tag: optional text)\nx-metric m = count(b where kind == \"own\" and tag absent)\nbegin audit\naudit w\nexpect m == 1\nend audit\n";

#[test]
fn a_where_law_carries_the_where_semantics() {
    // positive tooth: a law that drops the fold has another identifier
    assert_eq!(
        id(WHERE_LAW),
        "cc49774e027b30d1418d5c0e592be56347efb91738d8b5dba079be08ebf38436"
    );
    // the spelling of the condition does not count; its words do
    let spaced = WHERE_LAW.replace(
        "count(b where kind == \"own\" and tag absent)",
        "count(  b\twhere   kind ==  \"own\"\tand tag   absent )",
    );
    assert_eq!(id(&spaced), id(WHERE_LAW));
    let other = WHERE_LAW.replace("\"own\"", "\"Own\"");
    assert_ne!(id(&other), id(WHERE_LAW));
    // an operator joined to its literal does not read, so it has no identifier
    let joined = WHERE_LAW.replace("kind == \"own\"", "kind ==\"own\"");
    assert!(audit_law_from_file(&joined).is_err());
}

#[test]
fn a_name_or_a_comment_with_where_is_not_a_filtered_count() {
    // an input named `nowhere`: no fold (outside computation without the where semantics)
    let nowhere = "law w\nkind audit\nx-input nowhere list of text\nx-metric m = count(nowhere)\nbegin audit\naudit w\nexpect m == 2\nend audit\n";
    assert_eq!(
        id(nowhere),
        "08019454777c2e89fa32855433bacc82f4c1f18bcd572f49700143de099ced2d"
    );
    // `where` in a comment is not read
    let commented = nowhere.replace(
        "x-metric m = count(nowhere)",
        "x-metric m = count(nowhere) # count(b where kind absent)",
    );
    assert_eq!(id(&commented), id(nowhere));
}

#[test]
fn series_then_where() {
    let law = "law w\nkind audit\nx-input b list of record(kind: text)\nx-input l list of number\nx-metric m = count(b where kind == \"own\")\nx-series x = flashes_above(l, 60, 0.1, 0.8, 3)\nbegin audit\naudit w\nexpect m == 1\nend audit\n";
    let got = id(law);
    // series folded first, then the filtered count's (computed outside)
    assert_eq!(
        got,
        "02948f8e353ac453bc7a5ef96086364b4cdef2193315d6d37647603b039faebd"
    );
    // the swapped order is another identifier (computed outside)
    assert_ne!(
        got,
        "8b6e54d229d8901570eb9f68873bd5ad1212dc4741570a7cc45bbf3d32a208e0"
    );
}
