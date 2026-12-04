//! The bundled motion laws: every `.law` file in `alice-lol/laws/motion/` is exported by
//! `BUNDLED_MOTION_LAWS` with the same bytes, reads, carries its file name as its law name, and
//! has its identifier pinned here
//!
//! The expected set is the directory listing (read at test time), not the exported list, so a
//! law file added without an export, or an export left behind after its file is removed, fails.
//! The identifiers are recorded values: a change to a law text or to the motion semantics moves
//! them and must be recorded here deliberately.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::Path;

use alice_lol::motion_law::{bundled_motion_law, MotionLaw, BUNDLED_MOTION_LAWS};

/// `(law name, law_id)` of every bundled motion law; the heartbeat value is the one
/// `motion_law_oracle.rs` pins for the same file
const PINNED_IDS: &[(&str, &str)] = &[(
    "heartbeat",
    "3d34f21e2f67cb841361942df13e20a918354bdec0999f156f49fcc887298980",
)];

fn hex(b: &[u8]) -> String {
    use std::fmt::Write as _;
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

/// `(file stem, file text)` of every `.law` file in `laws/motion/`, in file-name order
fn law_files() -> Vec<(String, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("laws/motion");
    let mut files: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "law"))
        .map(|p| {
            let stem = p.file_stem().unwrap().to_str().unwrap().to_owned();
            (stem, std::fs::read_to_string(&p).unwrap())
        })
        .collect();
    files.sort();
    files
}

#[test]
fn every_law_file_is_exported_with_the_same_bytes() {
    let files = law_files();
    assert!(
        !files.is_empty(),
        "no .law file in laws/motion (compared nothing)"
    );
    let exported: Vec<(&str, &str)> = BUNDLED_MOTION_LAWS.to_vec();
    let expected: Vec<(&str, &str)> = files
        .iter()
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    assert_eq!(
        exported.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        expected.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        "BUNDLED_MOTION_LAWS names differ from the laws/motion file names"
    );
    for ((name, text), (_, file_text)) in exported.iter().zip(&expected) {
        assert_eq!(
            text, file_text,
            "{name}: exported text differs from the file"
        );
    }
}

#[test]
fn every_bundled_law_reads_under_its_file_name_and_its_id_is_pinned() {
    assert!(
        !BUNDLED_MOTION_LAWS.is_empty(),
        "no bundled motion law (compared nothing)"
    );
    assert_eq!(
        BUNDLED_MOTION_LAWS
            .iter()
            .map(|(n, _)| *n)
            .collect::<Vec<_>>(),
        PINNED_IDS.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        "every bundled law needs a pinned identifier, and no pin without a law"
    );
    for ((name, text), (_, id)) in BUNDLED_MOTION_LAWS.iter().zip(PINNED_IDS) {
        let law = MotionLaw::from_file(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(law.name(), *name, "{name}: the law line names another law");
        assert_eq!(hex(&law.law_id()), *id, "{name}: law_id moved");
    }
}

#[test]
fn the_lookup_returns_the_bundled_text_and_nothing_for_other_names() {
    for (name, text) in law_files() {
        assert_eq!(bundled_motion_law(&name), Some(text.as_str()), "{name}");
    }
    assert_eq!(bundled_motion_law("no_such_law"), None);
    assert_eq!(bundled_motion_law(""), None);
    // a name is matched whole, not by prefix or with the extension
    assert_eq!(bundled_motion_law("heart"), None);
    assert_eq!(bundled_motion_law("heartbeat.law"), None);
}
