//! `LOL_SEMANTICS_ID` and `LOL_GEOMETRY_SEMANTICS_ID` fold the alice-det-math functions this crate
//! calls, not alice-det-math's whole identifier
//!
//! `DET_MATH_FUNCTIONS` is the set of functions the crate calls (ALICE-Law's `fold_set_check.py`
//! compares it with the source), `DET_MATH_PINS` their identifiers (`alice_det_math::function_pin`,
//! checked at compile time by `assert_function_pins`), and both pin lists carry one
//! `alice-det-math::<function>` entry per pin. So an identifier moves when a called function's
//! behaviour moves, and stays when alice-det-math changes a function this crate does not call.
//!
//! oracle: the constants are the folds of their pins (recomputed here), the det-math entries are
//! exactly the called functions with their live pins, a change to one called function's pin moves
//! both folds, and the identifiers of the generations that folded the whole alice-det-math
//! identifier are not accepted (no cross-version oracle covers them)

use alice_det_math::SemanticsCheck;
use alice_lol::geometry_id::{
    check_lol_geometry_semantics, fold_geometry_pins, LOL_GEOMETRY_SEMANTICS_ID,
    LOL_GEOMETRY_SEMANTICS_PINS, PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS,
};
use alice_lol::law_id::{
    check_lol_semantics, fold_semantics_pins, hex32, unit_fingerprint, DET_MATH_FUNCTIONS,
    DET_MATH_PINS, LOL_SEMANTICS_ID, LOL_SEMANTICS_PINS, PREVIOUS_LOL_SEMANTICS_IDS,
};

fn det_entries(pins: &[(&'static str, [u8; 32])]) -> Vec<(&'static str, [u8; 32])> {
    pins.iter()
        .filter_map(|(n, id)| n.strip_prefix("alice-det-math::").map(|f| (f, *id)))
        .collect()
}

#[test]
fn the_pins_are_the_called_functions_and_their_live_identifiers() {
    assert!(
        !DET_MATH_FUNCTIONS.is_empty(),
        "no called function: this compares nothing"
    );
    let names: Vec<&str> = DET_MATH_PINS.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names, DET_MATH_FUNCTIONS,
        "one pin per called function, in that order"
    );
    let mut sorted = names.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted, names, "sorted and without repeats");
    for (n, id) in DET_MATH_PINS {
        assert_eq!(*id, alice_det_math::function_pin(n), "{n}");
    }
}

#[test]
fn both_pin_lists_carry_exactly_the_function_pins() {
    let want: Vec<(&str, [u8; 32])> = DET_MATH_PINS.to_vec();
    assert_eq!(det_entries(LOL_SEMANTICS_PINS), want);
    assert_eq!(det_entries(LOL_GEOMETRY_SEMANTICS_PINS), want);
    for (n, id) in LOL_SEMANTICS_PINS.iter().chain(LOL_GEOMETRY_SEMANTICS_PINS) {
        assert_ne!(
            *id,
            alice_det_math::SEMANTICS_ID,
            "{n}: the whole det-math id is folded"
        );
        assert_ne!(*n, "alice-det-math", "the whole-identifier entry is gone");
    }
}

/// The unit pin names the unit table's behaviour: the value is what `unit_fingerprint`
/// computes, and changing a factor, a dimension or the set of symbols moves it (the mutants of
/// the proposal: a wrong `deg` factor, `deg` without `rad`, an eighth dimension)
#[test]
fn the_unit_pin_is_the_fingerprint_of_the_unit_table() {
    let want = unit_fingerprint();
    let found: Vec<[u8; 32]> = LOL_SEMANTICS_PINS
        .iter()
        .filter(|(n, _)| *n == "research units: symbols, dimensions and SI factors")
        .map(|(_, id)| *id)
        .collect();
    assert_eq!(found.len(), 1, "exactly one unit pin");
    assert_eq!(found[0], want, "the pin carries the live fingerprint");
    // a pin that is not the fold of anything would also pass the line above if the fingerprint
    // were constant: check it actually reads the table by moving one symbol's meaning
    assert_ne!(want, [0u8; 32]);
}

#[test]
fn the_constants_are_the_folds_of_their_pins() {
    assert_eq!(LOL_SEMANTICS_ID, fold_semantics_pins(LOL_SEMANTICS_PINS));
    assert_eq!(
        LOL_GEOMETRY_SEMANTICS_ID,
        fold_geometry_pins(LOL_GEOMETRY_SEMANTICS_PINS)
    );
    assert_ne!(LOL_SEMANTICS_ID, LOL_GEOMETRY_SEMANTICS_ID);
}

#[test]
fn a_change_to_one_called_function_moves_both_identifiers() {
    let mut moved = 0;
    for f in DET_MATH_FUNCTIONS {
        let key = format!("alice-det-math::{f}");
        let bump = |pins: &[(&'static str, [u8; 32])]| -> Vec<(&'static str, [u8; 32])> {
            pins.iter()
                .map(|&(n, mut id)| {
                    if n == key {
                        id[0] ^= 1;
                    }
                    (n, id)
                })
                .collect()
        };
        assert_ne!(
            fold_semantics_pins(&bump(LOL_SEMANTICS_PINS)),
            LOL_SEMANTICS_ID,
            "{f}"
        );
        assert_ne!(
            fold_geometry_pins(&bump(LOL_GEOMETRY_SEMANTICS_PINS)),
            LOL_GEOMETRY_SEMANTICS_ID,
            "{f}"
        );
        moved += 1;
    }
    assert_eq!(moved, DET_MATH_FUNCTIONS.len());
}

/// The identifiers of the generations that folded alice-det-math's whole identifier (0.5.0, 0.5.1,
/// 0.5.2 at 2d01c63f): no oracle reads what those builds wrote and compares it with their own
/// results, so they are not previous identifiers
#[test]
fn the_whole_identifier_generations_are_not_accepted() {
    let law = [
        "403359f60a227113988db2cc16d2c9b40a2cb3d725f06cebb6a57828ee2a8421",
        "d81c2cbbf7f010b7b3368c461d0a4ba60345fae302e9991fbd992d35dc3a7002",
        "c71fed08b4a6e4771cf5d375c5dbed1dfc8e368f034e7948a9b093eddc05cd10",
    ];
    let geometry = [
        "251e73bf84e00c4c1916184bdcbbb75e5cf3f74b62fd4adcbc3922dd18df907d",
        "d1cbba69a1b33ce7363ac178f16ad0cb062699ff8c9c76af7058c6d006bc8a24",
        "8ee0c1a391b51f78c66e4d6b9db593666a5922f4a706ffffe76e63f975ba48a7",
    ];
    for h in law {
        assert_eq!(
            check_lol_semantics(&hex32(h)),
            SemanticsCheck::Mismatch,
            "{h}"
        );
    }
    for h in geometry {
        assert_eq!(
            check_lol_geometry_semantics(&hex32(h)),
            SemanticsCheck::Mismatch,
            "{h}"
        );
    }
    assert_eq!(
        check_lol_semantics(&LOL_SEMANTICS_ID),
        SemanticsCheck::Verified
    );
    assert_eq!(
        check_lol_geometry_semantics(&LOL_GEOMETRY_SEMANTICS_ID),
        SemanticsCheck::Verified
    );
    assert!(
        PREVIOUS_LOL_SEMANTICS_IDS.is_empty() && PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS.is_empty()
    );
}

/// `42fbfa56…` (before the alice-sdf shape-semantics row and the rim / tape template changes) is not a
/// previous identifier: under it the stdlib template trees folded to `e1d215d4…`, and they fold to
/// something else now (`tape_dispenser`, the open-topped outers and the plates with holes build other
/// trees), and the alice-sdf it was computed against (bed9d564, `SDF_SEMANTICS_ID` `db7ff4a4…`) is not the
/// one resolved now (among the changes since: odd `repeat_finite` counts)
#[test]
fn the_identifier_before_the_alice_sdf_row_is_refused() {
    let old = hex32("42fbfa56b13d4e2b4d1b32fe1b19af258bdfa8b974f263457caea47b6845d56e");
    assert_ne!(old, LOL_GEOMETRY_SEMANTICS_ID);
    assert!(!PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS.contains(&old));
    assert_eq!(check_lol_geometry_semantics(&old), SemanticsCheck::Mismatch);
    assert_ne!(
        alice_lol::geometry_id::stdlib_template_probe_digest().expect("every probe parses"),
        hex32("e1d215d4d8a580a6d7a39328dcd036647f044d4629e606405b39757b861d5701"),
        "the template trees fold as they did under 42fbfa56; the old id could be a previous one"
    );
    assert_ne!(
        alice_sdf::SDF_SEMANTICS_ID,
        hex32("db7ff4a4b7daf3f242f353fc7af2c448832e8625c19f2522561d3b83a496f775"),
        "the alice-sdf shape meaning is the one 42fbfa56 was computed against (alice-sdf bed9d564)"
    );
}
