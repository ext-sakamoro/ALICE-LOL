//! Angles in a quantitative law: the unit symbols `rad` and `deg`
//!
//! Expected values are the closed form written in this file, not the implementation's output:
//! one degree is π/180 radians, so 180 deg is exactly π (the three multiplications used here,
//! `180 * (π/180)`, `90 * (π/180)` and `360 * (π/180)`, land on `π`, `π/2` and `2π` with no
//! rounding residue — derived before this file was run).
//!
//! What the symbols buy and what they do not:
//!
//! - both are **dimensionless**, so the dimension check cannot separate `deg` from `rad` or
//!   either from a plain number: an angle may still be declared `1`, and `deg + rad` is a legal
//!   sum (it is also numerically right, because both sides are converted first)
//! - the factor converts the value to SI (radians) **before** the expression is evaluated, so a
//!   law written in degrees gets the trigonometry of degrees
//! - a **radian value arriving on a `deg` input is not caught**: it is inside a degree range and
//!   is scaled down by the factor. That limit is asserted here so it stays a known property
//!   instead of prose.
//!
//! Which mutation each test kills (run them to check the teeth, they are not hypothetical):
//!
//! | mutation | red |
//! |---|---|
//! | M1 `deg` factor π/180 → 1.0 | `deg_is_degrees`, `deg_and_rad_agree_on_the_same_angle` |
//! | M2 `deg` factor → 180/π (inverted) | the same two |
//! | M3 `deg`/`rad` given a dimension of their own | `an_angle_may_be_dimensionless_and_mixed` (sin of a dimensionful argument is refused) |
//! | M4 the range check moved after the conversion | `the_range_is_read_in_the_written_unit` |
//! | M5 `deg` added without `rad` | `rad_and_deg_both_parse` |
//! | M6 a factor changed without the pin moving | `semantics_id_from_function_pins::the_unit_pin_is_the_fingerprint_of_the_unit_table` |

// strict comparison is used only against a closed form computed in the written order here
#![allow(clippy::float_cmp, clippy::unwrap_used)]

use alice_lol::research_law::{Param, ResearchLaw, ResearchLawError, Unit, Var};
use alice_zip::law::{Provenance, ValidRange};

use core::f64::consts::PI;

const DEG: f64 = PI / 180.0;

const fn range(lo: f64, hi: f64) -> ValidRange {
    ValidRange { lo, hi }
}

fn prov() -> Provenance {
    Provenance::new("closed form", "stated")
}

/// `y = a` with `a` in `unit`: the output is the angle in radians (output unit `1`)
fn identity_angle(unit: &str, lo: f64, hi: f64) -> ResearchLaw {
    ResearchLaw::new(
        "angle",
        "a",
        Var::new("y", "1"),
        &[Var::new("a", unit)],
        &[],
        &[("a", range(lo, hi))],
        prov(),
    )
    .unwrap()
}

#[test]
fn rad_and_deg_both_parse() {
    // M5: adding one without the other leaves this red
    for sym in ["rad", "deg"] {
        let u = Unit::parse(sym).unwrap_or_else(|e| panic!("{sym}: {e:?}"));
        assert!(u.dimension().is_dimensionless(), "{sym} is dimensionless");
    }
    assert_eq!(Unit::parse("rad").unwrap().scale(), 1.0);
    assert_eq!(Unit::parse("deg").unwrap().scale(), DEG);
    // composites keep working through the same parser
    assert_eq!(Unit::parse("deg/s").unwrap().scale(), DEG);
    assert!(Unit::parse("deg/s").unwrap().dimension().exponents()[2] == -1);
}

#[test]
fn only_the_two_spellings_are_known() {
    for sym in ["degree", "degrees", "DEG", "Deg", "radian", "rads", "°"] {
        assert!(
            matches!(
                Unit::parse(sym),
                Err(ResearchLawError::UnknownUnit(_) | ResearchLawError::InvalidUnit { .. })
            ),
            "{sym} must not be a unit"
        );
    }
}

/// o1: a law written in degrees evaluates the angle in radians
#[test]
fn deg_is_degrees() {
    let law = identity_angle("deg", 0.0, 360.0);
    assert_eq!(law.evaluate(&[("a", 180.0)]).unwrap(), PI);
    assert_eq!(law.evaluate(&[("a", 90.0)]).unwrap(), PI / 2.0);
    assert_eq!(law.evaluate(&[("a", 360.0)]).unwrap(), 2.0 * PI);
    assert_eq!(law.evaluate(&[("a", 0.0)]).unwrap(), 0.0);
}

/// o2 / M4: the range is checked on the value as written, before the conversion
#[test]
fn the_range_is_read_in_the_written_unit() {
    let law = identity_angle("deg", 0.0, 360.0);
    // inside
    assert!(law.evaluate(&[("a", 359.999)]).is_ok());
    // outside, and not saved by rounding: the next double above the bound
    let just_over = f64::from_bits(360.0_f64.to_bits() + 1);
    assert!(just_over > 360.0);
    for v in [360.000_001, just_over, -0.000_001, f64::INFINITY] {
        assert!(
            matches!(
                law.evaluate(&[("a", v)]),
                Err(ResearchLawError::OutOfRange { .. })
            ),
            "{v} is outside [0, 360]"
        );
    }
    // if the check ran after the conversion, 0..360 radians would be the admitted set and
    // 360 deg (= 2π rad) would be rejected while 300 rad would pass
    assert!(law.evaluate(&[("a", 300.0)]).is_ok());
}

/// o3: the same angle written in the two units gives the same bits
#[test]
fn deg_and_rad_agree_on_the_same_angle() {
    let in_deg = identity_angle("deg", 0.0, 360.0);
    let in_rad = identity_angle("rad", 0.0, 2.0 * PI);
    for (d, r) in [(180.0, PI), (90.0, PI / 2.0), (360.0, 2.0 * PI)] {
        assert_eq!(
            in_deg.evaluate(&[("a", d)]).unwrap(),
            in_rad.evaluate(&[("a", r)]).unwrap(),
            "{d} deg vs {r} rad"
        );
    }
}

/// o4 / M3: an angle is dimensionless, so it goes into `sin` and the two spellings mix
#[test]
fn an_angle_may_be_dimensionless_and_mixed() {
    // sin of an angle declared in degrees: the law reads, which it would not if the symbols
    // carried a dimension of their own
    let sine = ResearchLaw::new(
        "sine",
        "sin(a)",
        Var::new("y", "1"),
        &[Var::new("a", "deg")],
        &[],
        &[("a", range(0.0, 360.0))],
        prov(),
    )
    .unwrap();
    // sin(90 deg) = sin(π/2) = 1 (the library's sine of the double nearest π/2)
    assert_eq!(sine.evaluate(&[("a", 90.0)]).unwrap(), 1.0);

    // a sum of the two spellings is a legal expression and is right after conversion
    let sum = ResearchLaw::new(
        "sum",
        "a+b",
        Var::new("y", "1"),
        &[Var::new("a", "deg"), Var::new("b", "rad")],
        &[],
        &[("a", range(0.0, 360.0)), ("b", range(0.0, 2.0 * PI))],
        prov(),
    )
    .unwrap();
    assert_eq!(
        sum.evaluate(&[("a", 180.0), ("b", PI)]).unwrap(),
        PI + PI,
        "180 deg + π rad is 2π"
    );
}

/// The limit this addition does **not** close: a radian value on a degree input is accepted and
/// silently scaled down. Pinned so that nobody reads the symbols as a guard against it.
#[test]
fn a_radian_value_on_a_degree_input_is_not_caught() {
    let law = identity_angle("deg", 0.0, 360.0);
    // someone passes π meaning "half a turn" to an input declared in degrees
    let got = law.evaluate(&[("a", PI)]).unwrap();
    assert!(
        law.evaluate(&[("a", PI)]).is_ok(),
        "it is inside the degree range, so nothing refuses it"
    );
    assert_eq!(got, PI * DEG, "it is read as π degrees");
    assert!(got < PI / 50.0, "and comes out ~57 times too small");
}

/// o5: the unit text is part of the identity, so the three spellings are three laws
#[test]
fn the_unit_text_separates_the_law_identifiers() {
    let semantics = alice_lol::law_id::LOL_SEMANTICS_ID;
    let ids: Vec<[u8; 32]> = ["deg", "rad", "1"]
        .iter()
        .map(|u| identity_angle(u, 0.0, 1.0).law_id(&semantics))
        .collect();
    assert_ne!(ids[0], ids[1], "deg and rad");
    assert_ne!(ids[0], ids[2], "deg and 1");
    assert_ne!(ids[1], ids[2], "rad and 1");
}

/// A parameter may also carry the unit (the factor applies there too)
#[test]
fn a_parameter_in_degrees_is_converted() {
    let law = ResearchLaw::new(
        "offset",
        "a+turn",
        Var::new("y", "1"),
        &[Var::new("a", "rad")],
        &[Param::new("turn", 180.0, 0.0, "deg")],
        &[("a", range(0.0, 1.0))],
        prov(),
    )
    .unwrap();
    assert_eq!(law.evaluate(&[("a", 0.0)]).unwrap(), PI);
}
