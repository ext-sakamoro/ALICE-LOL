//! Sequence laws (`kind sequence`, conformance/TASK.md "Sequence (`kind sequence`)"): the reader
//! accepts the laws the contract describes and refuses the others for the reason the contract
//! gives.
//!
//! oracle: `tests/data/sequence_law_cases.txt`, the one table of accept / refuse cases both readers
//! take (`scripts/test_law_rules.py` reads the same file); the tree of one accepted law is written
//! out by hand below, so the parse is pinned and not only its success

use alice_lol::law_input::InputType;
use alice_lol::rule_law::{
    sequence_law_from_file, SeqExpr, SequenceLit, SequencePath, SequenceRange, Strength,
};
use std::path::Path;

struct Case {
    name: String,
    law: String,
    /// `None` when the law reads; the phrase its reason contains when it does not
    refuses: Option<String>,
}

fn cases() -> Vec<Case> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/sequence_law_cases.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut out: Vec<Case> = Vec::new();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("=== ") {
            // the phrase may itself contain `|`, so only the first two are separators
            let parts: Vec<&str> = head.splitn(3, '|').map(str::trim).collect();
            let refuses = match parts.as_slice() {
                [_, "reads"] => None,
                [_, "refuses", phrase] => Some((*phrase).to_owned()),
                _ => panic!("case header `{line}`"),
            };
            out.push(Case {
                name: parts[0].to_owned(),
                law: String::new(),
                refuses,
            });
        } else if let Some(c) = out.last_mut() {
            c.law.push_str(line);
            c.law.push('\n');
        }
    }
    out
}

#[test]
fn every_case_of_the_table_reads_or_refuses_as_written() {
    let cases = cases();
    let (mut reads, mut refuses) = (0usize, 0usize);
    let mut wrong = Vec::new();
    for c in &cases {
        let got = sequence_law_from_file(&c.law);
        match (&c.refuses, got) {
            (None, Ok(_)) => reads += 1,
            (Some(phrase), Err(e)) if e.reason.contains(phrase.as_str()) => refuses += 1,
            (None, Err(e)) => wrong.push(format!("{}: should read, got: {e}", c.name)),
            (Some(phrase), Ok(_)) => {
                wrong.push(format!("{}: should refuse (`{phrase}`), it read", c.name));
            }
            (Some(phrase), Err(e)) => wrong.push(format!(
                "{}: refused for another reason: `{}` (expected `{phrase}`)",
                c.name, e.reason
            )),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // the counts are printed so a report quotes them from this line (cargo test -- --nocapture)
    println!("sequence law cases: {reads} read, {refuses} refused");
    // the table has teeth on both sides, and it was read at all
    assert!(reads >= 10, "only {reads} accepted cases in the table");
    assert!(refuses >= 30, "only {refuses} refused cases in the table");
}

#[test]
fn the_tree_of_the_base_law_is_the_one_written_by_hand() {
    let c = cases()
        .into_iter()
        .find(|c| c.name.starts_with("base:"))
        .expect("the base case");
    let law = sequence_law_from_file(&c.law).expect("the base law reads");
    assert_eq!(law.sequence(), "panels");
    assert_eq!(law.element(), "p");
    assert_eq!(law.min(), 2);
    assert_eq!(law.inputs().len(), 2);
    assert_eq!(law.inputs()[1], ("title".to_owned(), InputType::Text));
    assert!(matches!(law.element_type(), InputType::Record(fs) if fs.len() == 3));
    assert_eq!(law.rules().len(), 2);
    assert_eq!(law.groups().len(), 1);
    assert_eq!(law.groups()[0].name(), "causality");
    assert_eq!(
        law.groups()[0].labels(),
        ["contact_forward", "contact_anywhere"]
    );

    let path = |root: &str, fields: &[&str]| SequencePath {
        root: root.to_owned(),
        fields: fields.iter().map(|f| (*f).to_owned()).collect(),
    };
    let has = |root: &str, word: &str| {
        SeqExpr::Has(
            path(root, &["beats"]),
            Box::new(SeqExpr::Lit(SequenceLit::Text(word.to_owned()))),
        )
    };
    let forward = &law.rules()[0];
    assert_eq!(forward.label(), "contact_forward");
    assert_eq!(forward.strength(), Strength::Soft);
    assert!(!forward.first());
    assert_eq!(
        *forward.expr(),
        SeqExpr::Implies(
            Box::new(has("p", "contact")),
            Box::new(SeqExpr::Any {
                var: "q".to_owned(),
                range: SequenceRange::After("p".to_owned()),
                body: Box::new(has("q", "reaction")),
            }),
        )
    );
    let anywhere = &law.rules()[1];
    assert_eq!(anywhere.strength(), Strength::Hard);
    assert_eq!(
        *anywhere.expr(),
        SeqExpr::Implies(
            Box::new(has("p", "contact")),
            Box::new(SeqExpr::Any {
                var: "q".to_owned(),
                range: SequenceRange::Except("p".to_owned()),
                body: Box::new(has("q", "reaction")),
            }),
        )
    );
}

fn law_with_rule(expr: &str) -> String {
    format!(
        "kind sequence\nx-input panels list of record(beats: list of text)\nover panels as p\nrule some hard: {expr}\nexample {{\"panels\": [{{\"beats\": []}}]}}\n"
    )
}

#[test]
fn the_token_and_depth_limits_hold_exactly() {
    // 256 tokens read, 257 do not: `true and true ...` has 2k - 1 tokens; `not false` in place of
    // the first `true` is one more, `not not true` two more (the rule stays true on the example)
    let at = (1..=127).map(|_| "true").collect::<Vec<_>>().join(" and ");
    let exact = format!("not false and {at}");
    assert_eq!(exact.split_whitespace().count(), 256);
    assert!(sequence_law_from_file(&law_with_rule(&exact)).is_ok());
    let over = format!("not not true and {at}");
    assert_eq!(over.split_whitespace().count(), 257);
    let e = sequence_law_from_file(&law_with_rule(&over)).unwrap_err();
    assert!(e.reason.contains("at most 256 tokens"), "{e}");

    // 64 levels read, 65 do not: each parenthesis is one level
    let deep = |n: usize| format!("{}true{}", "(".repeat(n), ")".repeat(n));
    assert!(sequence_law_from_file(&law_with_rule(&deep(64))).is_ok());
    let e = sequence_law_from_file(&law_with_rule(&deep(65))).unwrap_err();
    assert!(e.reason.contains("at most 64 levels"), "{e}");
    // a quantifier is one level too: 63 parentheses around one quantifier read, 64 do not
    // (`all` over the empty range after the one element holds, so the example holds)
    let q_in = |n: usize| format!("{}all q after p: true{}", "(".repeat(n), ")".repeat(n));
    assert!(sequence_law_from_file(&law_with_rule(&q_in(63))).is_ok());
    let e = sequence_law_from_file(&law_with_rule(&q_in(64))).unwrap_err();
    assert!(e.reason.contains("at most 64 levels"), "{e}");
    // and so is a call
    let c_in = |n: usize| format!("{}empty(p.beats){}", "(".repeat(n), ")".repeat(n));
    assert!(sequence_law_from_file(&law_with_rule(&c_in(63))).is_ok());
    let e = sequence_law_from_file(&law_with_rule(&c_in(64))).unwrap_err();
    assert!(e.reason.contains("at most 64 levels"), "{e}");
}

#[test]
fn the_reason_names_the_line() {
    let law = "kind sequence\nx-input panels list of record(beats: list of text)\nover panels as p\nrule some hard: p.beat\nexample {\"panels\": [{\"beats\": []}]}\n";
    let e = sequence_law_from_file(law).unwrap_err();
    assert_eq!(e.line, 4, "{e}");
    assert!(e.reason.contains("no field `beat`"), "{e}");
}

fn hex(b: [u8; 32]) -> String {
    use std::fmt::Write as _;
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

#[test]
fn the_sequence_semantics_are_their_own_and_measured() {
    use alice_lol::law_id::fold_semantics_pins;
    use alice_lol::rule_law::{
        sequence_semantics_fingerprints, RULE_SEMANTICS_ID, SEQUENCE_SEMANTICS_ID,
        SEQUENCE_SEMANTICS_PINS,
    };
    // the sequence kind has its own semantics, not the rule kinds' expressions
    assert_ne!(SEQUENCE_SEMANTICS_ID, RULE_SEMANTICS_ID);
    let measured = sequence_semantics_fingerprints();
    assert_eq!(measured.len(), SEQUENCE_SEMANTICS_PINS.len());
    for ((name, pinned), (m_name, m)) in SEQUENCE_SEMANTICS_PINS.iter().zip(&measured) {
        assert_eq!(name, m_name);
        assert_eq!(
            hex(*m),
            hex(*pinned),
            "pin `{name}` is not the measured behaviour"
        );
    }
    assert_eq!(
        hex(fold_semantics_pins(SEQUENCE_SEMANTICS_PINS)),
        hex(SEQUENCE_SEMANTICS_ID)
    );
}

/// `(law name, law text, request JSON, expected answer line)` of `tests/data/sequence_law_answers.txt`
fn answer_cases() -> Vec<(String, String, String, String)> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/sequence_law_answers.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut laws: Vec<(String, String)> = Vec::new();
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("=== law ") {
            laws.push((name.trim().to_owned(), String::new()));
        } else if let Some(rest) = line.strip_prefix("--- ") {
            let parts: Vec<&str> = rest.splitn(3, '|').map(str::trim).collect();
            let [name, request, expected] = parts.as_slice() else {
                panic!("answer line `{line}`");
            };
            let (law_name, law) = laws.last().expect("a law before the first request");
            out.push((
                format!("{law_name}: {name}"),
                law.clone(),
                (*request).to_owned(),
                (*expected).to_owned(),
            ));
        } else if line.starts_with('#') {
            // a comment of the table
        } else if let Some((_, law)) = laws.last_mut() {
            law.push_str(line);
            law.push('\n');
        }
    }
    out
}

#[test]
fn every_answer_of_the_table_is_the_one_written_by_hand() {
    use alice_lol::law_input::parse_json;
    use alice_lol::rule_law::wire_line;
    let cases = answer_cases();
    let mut wrong = Vec::new();
    let mut compared = 0usize;
    for (name, law, request, expected) in &cases {
        let law = sequence_law_from_file(law).unwrap_or_else(|e| panic!("{name}: {e}"));
        let req = parse_json(request).unwrap_or_else(|e| panic!("{name}: request JSON: {e}"));
        let got = wire_line(&law.respond(&req));
        compared += 1;
        if got != *expected {
            wrong.push(format!("{name}:\n  expected {expected}\n  got      {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    println!("sequence law answers: {compared} compared");
    assert!(compared >= 15, "only {compared} answers compared");
}

#[test]
fn every_bundled_sequence_law_reads_and_is_the_file_under_laws() {
    use alice_lol::rule_law::{
        bundled_sequence_law, rule_law_from_file, RuleLaw, BUNDLED_SEQUENCE_LAWS,
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut n = 0usize;
    for (name, text) in BUNDLED_SEQUENCE_LAWS {
        let on_disk = std::fs::read_to_string(root.join("laws/scene").join(format!("{name}.law")))
            .unwrap_or_else(|e| panic!("laws/scene/{name}.law: {e}"));
        assert_eq!(on_disk, *text, "{name}: the bundled text is the file");
        assert_eq!(bundled_sequence_law(name), Some(*text));
        let law = rule_law_from_file(text).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(
            matches!(law, RuleLaw::Sequence(_)),
            "{name} reads as a sequence law"
        );
        n += 1;
    }
    assert!(n >= 3, "only {n} bundled sequence laws");
    assert_eq!(bundled_sequence_law("no_such_law"), None);
    // every .law under laws/scene is bundled (a file added without the constant fails here)
    let files = std::fs::read_dir(root.join("laws/scene"))
        .expect("laws/scene")
        .filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "law"))
        .count();
    assert_eq!(
        files, n,
        "laws/scene has {files} law files, {n} are bundled"
    );
}

/// `(case, bundled law name, request JSON, expected answer line)` of `tests/data/scene_law_answers.txt`
fn scene_answer_cases() -> Vec<(String, String, String, String)> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/scene_law_answers.txt");
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut law: Option<String> = None;
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("=== bundled ") {
            law = Some(name.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("--- ") {
            let parts: Vec<&str> = rest.splitn(3, '|').map(str::trim).collect();
            let [name, request, expected] = parts.as_slice() else {
                panic!("answer line `{line}`");
            };
            let law = law
                .clone()
                .expect("a `=== bundled <name>` line before the first request");
            out.push((
                format!("{law}: {name}"),
                law,
                (*request).to_owned(),
                (*expected).to_owned(),
            ));
        }
    }
    out
}

#[test]
fn every_bundled_scene_law_gives_the_hand_written_answers() {
    use alice_lol::law_input::parse_json;
    use alice_lol::rule_law::{bundled_sequence_law, rule_law_from_file, wire_line, RuleLaw};
    let cases = scene_answer_cases();
    let mut wrong = Vec::new();
    let mut compared = 0usize;
    let mut findings = 0usize;
    let mut quiet = 0usize;
    for (name, law_name, request, expected) in &cases {
        let text = bundled_sequence_law(law_name).unwrap_or_else(|| panic!("{name}: not bundled"));
        let law = match rule_law_from_file(text) {
            Ok(RuleLaw::Sequence(s)) => s,
            other => panic!("{name}: {other:?}"),
        };
        let req = parse_json(request).unwrap_or_else(|e| panic!("{name}: request JSON: {e}"));
        let got = wire_line(&law.respond(&req));
        compared += 1;
        if expected.contains("\"violations\": []") {
            quiet += 1;
        } else if expected.contains("\"violations\": [\"") {
            findings += 1;
        }
        if got != *expected {
            wrong.push(format!("{name}:\n  expected {expected}\n  got      {got}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    println!("scene law answers: {compared} compared ({quiet} without a finding, {findings} with)");
    assert!(compared >= 6, "only {compared} scene answers compared");
    // every bundled law has a no-finding and a finding case
    for law in ["ellipsis_recovery", "show_tell_split", "tension_absence"] {
        let of_law: Vec<&(String, String, String, String)> =
            cases.iter().filter(|(_, l, _, _)| l == law).collect();
        assert!(
            of_law
                .iter()
                .any(|(_, _, _, e)| e.contains("\"violations\": []")),
            "{law}: no case without a finding"
        );
        assert!(
            of_law
                .iter()
                .any(|(_, _, _, e)| e.contains("\"violations\": [\"")),
            "{law}: no case with a finding"
        );
    }
}
