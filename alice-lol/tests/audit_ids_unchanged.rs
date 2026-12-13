//! The identifiers of the audit laws that read before filtered counts existed do not move.
//!
//! `tests/data/audit_law_ids.txt` was written by this same test run in record mode
//! (`AUDIT_IDS_RECORD=<file>`) on the commit before filtered counts, so its values come from the
//! earlier code. Every audit law file under `laws/` and every audit law text of
//! `conformance/probes.json` that read then is compared now; 0 compared is a failure, and an
//! audit law file under `laws/` without a recorded identifier is one too.

use alice_lol::law_id::LOL_SEMANTICS_ID;
use alice_lol::law_input::{audit_law_from_file, parse_json, Json};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn hex(b: &[u8]) -> String {
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

fn law_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("laws/")
        .map(|e| e.expect("entry").path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            law_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "law") {
            out.push(p);
        }
    }
}

/// (source, identifier) of every audit law that reads: files under laws/, then probe texts
fn current() -> BTreeMap<String, String> {
    let root = root();
    let mut out = BTreeMap::new();
    let mut files = Vec::new();
    law_files(&root.join("laws"), &mut files);
    for p in files {
        let text = std::fs::read_to_string(&p).expect("a law file");
        if let Ok(law) = audit_law_from_file(&text) {
            let rel = p.strip_prefix(&root).expect("under the root");
            out.insert(
                format!("file:{}", rel.to_string_lossy().replace('\\', "/")),
                hex(&law.law_id(&LOL_SEMANTICS_ID)),
            );
        }
    }
    let probes = std::fs::read_to_string(root.join("conformance/probes.json")).expect("probes");
    let Json::Array(probes) = parse_json(&probes).expect("probes.json reads") else {
        panic!("probes.json is not an array")
    };
    for p in &probes {
        if let Some(Json::Text(text)) = p.get("law_text") {
            if let Ok(law) = audit_law_from_file(text) {
                let key = hex(&Sha256::digest(text.as_bytes()))[..16].to_owned();
                out.insert(format!("probe:{key}"), hex(&law.law_id(&LOL_SEMANTICS_ID)));
            }
        }
    }
    out
}

#[test]
fn audit_law_identifiers_did_not_move() {
    let now = current();
    if let Ok(path) = std::env::var("AUDIT_IDS_RECORD") {
        let mut text = String::from(
            "# identifiers of the audit laws that read before filtered counts existed (laws/ files,\n# then probe law texts by the SHA-256 of the text, first 16 hex): written by tests/audit_ids_unchanged.rs\n",
        );
        for (k, v) in &now {
            let _ = writeln!(text, "{k} {v}");
        }
        std::fs::write(path, text).expect("write");
        return;
    }
    let recorded = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/audit_law_ids.txt"),
    )
    .expect("tests/data/audit_law_ids.txt");
    let mut compared = 0;
    for line in recorded
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let (k, v) = line.split_once(' ').expect("`<source> <id>`");
        let got = now
            .get(k)
            .unwrap_or_else(|| panic!("{k}: recorded, no longer an audit law that reads"));
        assert_eq!(got, v, "{k}: the identifier moved");
        compared += 1;
    }
    let files = now.keys().filter(|k| k.starts_with("file:")).count();
    let recorded_files = recorded.lines().filter(|l| l.starts_with("file:")).count();
    assert_eq!(
        files, recorded_files,
        "an audit law file under laws/ has no recorded identifier"
    );
    println!("audit law identifiers compared: {compared} (files {recorded_files})");
    assert!(compared > 0, "no identifier was compared");
}
