//! Where each numeric literal of a proportion law stands, and which literals feed a value
//!
//! The expected lines and columns below are counted by hand from the law texts (1-based byte
//! column of the literal's first character), not printed by the code under test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

use alice_lol::proportion_law::{LiteralId, LiteralRole, ProportionLaw};
use alice_lol::research_law::LawExpr;

// line 3: param a (default col 18, lo 26, hi 28); line 4: param b (18, 28, 30)
// line 5: let c = 1.5 (col 9, read by nothing below but d)
// line 6: let d = a * 4 + c (the 4 at col 13); line 7: let e = d - 0.25 * b (col 13): a chain 2 deep
// line 8: out f = e + 1e-3 (col 13); line 9: point g = (a, 2.5e2, -0.5) (cols 15 and 23)
// line 10: require b <= 0.75 (col 14)
const BASE: &str = "law base
kind proportion
param a number = 2 range 1 3
param b number = 0.5 range 0 1
let c = 1.5
let d = a * 4 + c
let e = d - 0.25 * b
out f = e + 1e-3
point g = (a, 2.5e2, -0.5)
require b <= 0.75
";

// line 4: a restated (default col 18, lo 28, hi 30); line 5: the let c promoted (18, 29, 31)
// line 6: out h = d * 2 (col 13)
const KID: &str = "law kid
kind proportion
derive base base.lol
param a number = 2.5 range 2 3
param c number = 1.25 range 1 2
out h = d * 2
";

fn id(source: &str, line: usize, col: usize) -> LiteralId {
    LiteralId {
        source: source.to_owned(),
        line,
        col,
    }
}

fn ids(v: &[alice_lol::proportion_law::Literal]) -> Vec<(String, usize, usize)> {
    v.iter()
        .map(|l| (l.id.source.clone(), l.id.line, l.id.col))
        .collect()
}

fn t(source: &str, line: usize, col: usize) -> (String, usize, usize) {
    (source.to_owned(), line, col)
}

fn laws() -> (ProportionLaw, ProportionLaw) {
    let base = ProportionLaw::from_file_with_source(BASE, "base.lol", &[]).unwrap();
    let kid = ProportionLaw::from_file_with_source(KID, "kid.lol", &[("base", &base)]).unwrap();
    (base, kid)
}

#[test]
fn every_literal_of_the_base_law_by_hand() {
    let (base, _) = laws();
    let got: Vec<_> = base
        .literals()
        .iter()
        .map(|l| (l.id.line, l.id.col, l.value, l.role, l.of.clone()))
        .collect();
    let want = vec![
        (3, 18, 2.0, LiteralRole::Default, "a".to_owned()),
        (3, 26, 1.0, LiteralRole::Range, "a".to_owned()),
        (3, 28, 3.0, LiteralRole::Range, "a".to_owned()),
        (4, 18, 0.5, LiteralRole::Default, "b".to_owned()),
        (4, 28, 0.0, LiteralRole::Range, "b".to_owned()),
        (4, 30, 1.0, LiteralRole::Range, "b".to_owned()),
        (5, 9, 1.5, LiteralRole::Expr, "c".to_owned()),
        (6, 13, 4.0, LiteralRole::Expr, "d".to_owned()),
        (7, 13, 0.25, LiteralRole::Expr, "e".to_owned()),
        (8, 13, 0.001, LiteralRole::Expr, "f".to_owned()),
        (9, 15, 250.0, LiteralRole::Expr, "g".to_owned()),
        (9, 23, 0.5, LiteralRole::Expr, "g".to_owned()),
        (10, 14, 0.75, LiteralRole::Guard, "b <= 0.75".to_owned()),
    ];
    assert_eq!(got, want);
    assert!(base.literals().iter().all(|l| l.id.source == "base.lol"));
    assert!(base.shadowed().is_empty());
}

#[test]
fn derive_shadows_the_restated_default_and_the_promoted_let() {
    let (_, kid) = laws();
    let sh: Vec<_> = kid
        .shadowed()
        .iter()
        .map(|s| (s.literal.id.clone(), s.by.clone()))
        .collect();
    let by4 = ("kid.lol".to_owned(), 4);
    let by5 = ("kid.lol".to_owned(), 5);
    assert_eq!(
        sh,
        vec![
            (id("base.lol", 3, 18), by4.clone()),
            (id("base.lol", 3, 26), by4.clone()),
            (id("base.lol", 3, 28), by4),
            (id("base.lol", 5, 9), by5),
        ]
    );
    // the live literals: the shadowed ones are gone, the kid's own are there
    let live = ids(&kid.literals());
    for s in kid.shadowed() {
        assert!(!kid.literals().iter().any(|l| l.id == s.literal.id));
    }
    assert_eq!(
        live,
        vec![
            t("base.lol", 4, 18),
            t("base.lol", 4, 28),
            t("base.lol", 4, 30),
            t("base.lol", 6, 13),
            t("base.lol", 7, 13),
            t("base.lol", 8, 13),
            t("base.lol", 9, 15),
            t("base.lol", 9, 23),
            t("base.lol", 10, 14),
            t("kid.lol", 4, 18),
            t("kid.lol", 4, 28),
            t("kid.lol", 4, 30),
            t("kid.lol", 5, 18),
            t("kid.lol", 5, 29),
            t("kid.lol", 5, 31),
            t("kid.lol", 6, 13),
        ]
    );
}

#[test]
fn feeding_follows_the_let_chain_and_drops_bound_defaults() {
    let (_, kid) = laws();
    // c set by bind: its default (kid 5:18) feeds nothing
    let b = kid.bind(&[("c", 1.75)]).unwrap();
    assert_eq!(
        ids(&b.feeding("h").unwrap()),
        vec![
            t("base.lol", 6, 13),
            t("kid.lol", 4, 18),
            t("kid.lol", 6, 13)
        ]
    );
    // e -> d (-> a, c) and b: two levels of let
    assert_eq!(
        ids(&b.feeding("e").unwrap()),
        vec![
            t("base.lol", 4, 18),
            t("base.lol", 6, 13),
            t("base.lol", 7, 13),
            t("kid.lol", 4, 18)
        ]
    );
    assert_eq!(
        ids(&b.feeding("f").unwrap()),
        vec![
            t("base.lol", 4, 18),
            t("base.lol", 6, 13),
            t("base.lol", 7, 13),
            t("base.lol", 8, 13),
            t("kid.lol", 4, 18)
        ]
    );
    assert_eq!(
        ids(&b.feeding("g").unwrap()),
        vec![
            t("base.lol", 9, 15),
            t("base.lol", 9, 23),
            t("kid.lol", 4, 18)
        ]
    );
    assert_eq!(ids(&b.feeding("a").unwrap()), vec![t("kid.lol", 4, 18)]);
    assert!(b.feeding("c").unwrap().is_empty());
    assert!(b.feeding("nothing").is_none());
    assert_eq!(ids(&b.bound_defaults()), vec![t("kid.lol", 5, 18)]);
    // nothing bound: c's default feeds h
    let d = kid.bind(&[]).unwrap();
    assert_eq!(
        ids(&d.feeding("h").unwrap()),
        vec![
            t("base.lol", 6, 13),
            t("kid.lol", 4, 18),
            t("kid.lol", 5, 18),
            t("kid.lol", 6, 13)
        ]
    );
    assert!(d.bound_defaults().is_empty());
    // a guard or a bound never feeds
    for name in ["d", "e", "f", "g", "h"] {
        assert!(d
            .feeding(name)
            .unwrap()
            .iter()
            .all(|l| matches!(l.role, LiteralRole::Default | LiteralRole::Expr)));
    }
}

#[test]
fn the_label_is_not_part_of_the_law() {
    let (base, kid) = laws();
    let plain = ProportionLaw::from_file(BASE).unwrap();
    assert_eq!(plain, base);
    assert_eq!(plain.law_id(), base.law_id());
    assert!(plain.literals().iter().all(|l| l.id.source.is_empty()));
    let kid_plain = ProportionLaw::from_file_with(KID, &[("base", &plain)]).unwrap();
    assert_eq!(kid_plain, kid);
    assert_eq!(kid_plain.law_id(), kid.law_id());
    assert_eq!(
        kid_plain
            .bind(&[("c", 1.75)])
            .unwrap()
            .outputs()
            .collect::<Vec<_>>(),
        kid.bind(&[("c", 1.75)])
            .unwrap()
            .outputs()
            .collect::<Vec<_>>()
    );
}

#[test]
fn tokens_by_hand() {
    assert_eq!(LawExpr::number_tokens("1e-3").unwrap(), vec![(0, 0.001)]);
    assert_eq!(LawExpr::number_tokens("2.5e2").unwrap(), vec![(0, 250.0)]);
    assert_eq!(LawExpr::number_tokens("-0.5").unwrap(), vec![(1, 0.5)]);
    assert!(LawExpr::number_tokens("p2 + atan2(x, y2)")
        .unwrap()
        .is_empty());
    assert_eq!(
        LawExpr::number_tokens("x * 4 - 3").unwrap(),
        vec![(4, 4.0), (8, 3.0)]
    );
}
