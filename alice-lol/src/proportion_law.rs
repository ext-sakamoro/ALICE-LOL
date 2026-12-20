//! Proportion laws (`kind proportion`): named measurements computed from named parameters
//!
//! A proportion law declares parameters (each with a default and a range), intermediate values
//! and named outputs: scalars (`out`) and points (`point`, three scalars). It knows nothing of
//! what the numbers measure; a consumer reads the outputs by name. The same law and the same
//! parameter values give the same bits on every platform: the expressions are the expressions
//! of research laws (`f64` without fused multiply-add, `alice-det-math` for every function) and
//! the outputs stay `f64`.
//!
//! ```text
//! law limb
//! kind proportion
//! claim a limb of two segments, the upper a fixed share of the whole
//! param length number = 0.3 range 0.2 0.4
//! let upper = 0.55 * length
//! out lower = length - upper
//! point joint = (0, -upper, 0)
//! ```
//!
//! # Lines
//!
//! - `law <name>` first, then `kind proportion`; `claim` / `source` lines are notes (not in the
//!   identifier); `#` starts a comment line
//! - `param <name> number = <default> range <lo> <hi>`: a named number, `lo <= default <= hi`
//! - `let <name> = <expr>`: a value for the later lines, before any `out` or `point`
//! - `out <name> = <expr>`: a named output
//! - `point <name> = (<expr>, <expr>, <expr>)`: a named output of three numbers
//! - `require <expr> <= <expr>`: a limit between values (parameters and earlier lets): values
//!   for which it does not hold are refused by [`ProportionLaw::bind`], naming the line
//! - `derive <law> <file>`, right after `kind`: the law starts as a copy of that law (its
//!   parameters, lets, requires and outputs, in order) and its own lines then restate a
//!   parameter with its own default and range, turn a `let` that reads no name into a
//!   parameter, or add parameters, lets, requires and outputs. Redefining one of the other law's
//!   lets or outputs is refused, so a derived law has every output of the law it derives from.
//!   The file is the other law's path relative to this one; it is read by the caller and given
//!   to [`ProportionLaw::from_file_with`] (the library reads no files)
//!
//! Expressions read `pi`, the parameters and the earlier `let` values (not outputs). Every name
//! is declared once across parameters, lets and outputs. A law has at least one output, and its
//! defaults must give finite outputs and hold every `require`.

use std::collections::BTreeSet;
use std::fmt;

use crate::law_id::{fold_semantics_pins, hex32, LawIdHasher};
use crate::motion_law::SampleError;
use crate::research_law::{CompiledExpr, LawExpr};

/// The kind tag of a proportion law, hashed into its identifier
pub const PROPORTION_LAW_KIND: &[u8] = b"lol.law.proportion/v1";

/// The most parameters
pub const MAX_PARAMS: usize = 64;
/// The most `let` lines
pub const MAX_LETS: usize = 256;
/// The most outputs (`out` and `point` lines together)
pub const MAX_OUTPUTS: usize = 256;
/// The most lines
pub const MAX_LINES: usize = 1024;
/// The words a line of a proportion law may start with
///
/// Comment and blank lines aside, the whole vocabulary of its lines. The parser refuses a line
/// whose first word is not here before it reads the line, so a reader of law text (a check on the
/// numbers a law holds, say) can tell a law line from any other line by this table alone
pub const LINE_WORDS: &[&str] = &[
    "law", "kind", "derive", "claim", "source", "group", "param", "let", "out", "point", "require",
];

/// What the reading of a proportion law means, as pins measured from the behaviour of this
/// module ([`proportion_semantics_fingerprints`]; the oracle recomputes every one)
pub const PROPORTION_SEMANTICS_PINS: &[(&str, [u8; 32])] = &[
    (
        "proportion: f64 outputs of research-law expressions, a point as three outputs",
        hex32("bce1bc51a00e87e95b767ecb8a67e909ba9b107c5636ec388d9e604315a5f03d"),
    ),
    (
        "proportion: the expression functions of research laws",
        hex32("ee1b39dde2b1e577892f19daee2fb514a7b43f56be7d2211061de1ddac28fad3"),
    ),
];

/// The fold of [`PROPORTION_SEMANTICS_PINS`] (the oracle checks the two agree)
pub const PROPORTION_SEMANTICS_ID: [u8; 32] =
    hex32("af7e33a7437f2a5478f620bc7d02f6a8b242090754d23d66b03cdd11472e975d");

/// A proportion law that does not read, with the line it was on (0 for the whole file)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProportionLawError {
    /// the 1-based line, 0 when the problem is not on one line
    pub line: usize,
    /// what is wrong
    pub message: String,
}

impl fmt::Display for ProportionLawError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line == 0 {
            write!(f, "proportion law: {}", self.message)
        } else {
            write!(f, "proportion law, line {}: {}", self.line, self.message)
        }
    }
}

impl std::error::Error for ProportionLawError {}

fn err(line: usize, message: impl Into<String>) -> ProportionLawError {
    ProportionLawError {
        line,
        message: message.into(),
    }
}

/// An unordered set of parameter tuples: `group <name>: <param> <param> …` lines with the same name,
/// each line one member (a tuple, its parameters in line order), every member of the same length
///
/// The members are interchangeable (the knots of a set of tails, say): an instance that swaps two
/// members is the same instance, so a reader that names an instance (a variant identifier)
/// canonicalises the members first. A parameter is in at most one member of one group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnobGroup {
    /// the group's name
    pub name: String,
    /// its members, in file order; each a list of parameter names
    pub members: Vec<Vec<String>>,
}

/// A declared parameter
#[derive(Debug, Clone, PartialEq)]
pub struct ProportionParam {
    /// its name
    pub name: String,
    /// the value used when none is given
    pub default: f64,
    /// the smallest value
    pub lo: f64,
    /// the largest value
    pub hi: f64,
}

/// Where a numeric literal of a law file stands: the source label the reader gave
/// ([`ProportionLaw::from_file_with_source`]; empty for the other readers), its 1-based line and
/// its 1-based byte column
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiteralId {
    /// the label of the file, as the reader gave it
    pub source: String,
    /// 1-based line
    pub line: usize,
    /// 1-based byte column of the literal's first character
    pub col: usize,
}

/// What a literal is on its line
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralRole {
    /// a parameter's default
    Default,
    /// a parameter's `lo` or `hi`: [`ProportionLaw::bind`] refuses a value outside them and never
    /// clamps, so they feed no value
    Range,
    /// a constant inside a `let`, `out` or `point` expression
    Expr,
    /// a constant inside a `require`: it refuses values, it feeds none
    Guard,
}

/// A numeric literal of a law file
#[derive(Debug, Clone, PartialEq)]
pub struct Literal {
    /// where it stands
    pub id: LiteralId,
    /// its value as written (a sign before an expression constant is an operator, not part of it)
    pub value: f64,
    /// what it is on its line
    pub role: LiteralRole,
    /// the parameter or line it belongs to (a `require`: the require's text)
    pub of: String,
}

/// A literal that no longer feeds the law: a derived law restated the parameter it was the default
/// or range of, or turned the `let` it was in into a parameter
#[derive(Debug, Clone, PartialEq)]
pub struct Shadowed {
    /// the literal
    pub literal: Literal,
    /// the line of the derived law that replaced it: (source label, 1-based line)
    pub by: (String, usize),
}

/// The literals of a law, in parallel with its parameters, lets, outputs and requires
#[derive(Debug, Clone, Default)]
struct Provenance {
    /// default, lo, hi of each parameter
    params: Vec<[Literal; 3]>,
    lets: Vec<Vec<Literal>>,
    outputs: Vec<Vec<Literal>>,
    requires: Vec<Vec<Literal>>,
    shadowed: Vec<Shadowed>,
}

/// Where the literals stand is not part of a law: the same text read under two labels is the same
/// law (equal, and the same [`ProportionLaw::law_id`], which never reads this)
impl PartialEq for Provenance {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Line {
    name: String,
    exprs: Vec<LawExpr>,
    codes: Vec<CompiledExpr>,
}

/// A `require` line: `left <= right`
#[derive(Debug, Clone, PartialEq)]
struct Require {
    text: String,
    exprs: [LawExpr; 2],
    codes: Vec<CompiledExpr>,
}

/// A proportion law (`kind proportion`)
#[derive(Debug, Clone, PartialEq)]
pub struct ProportionLaw {
    name: String,
    params: Vec<ProportionParam>,
    /// `group` lines: unordered sets of parameter tuples, in file order (see [`KnobGroup`])
    groups: Vec<KnobGroup>,
    lets: Vec<Line>,
    /// `out` lines have one expression, `point` lines three, in file order
    outputs: Vec<Line>,
    requires: Vec<Require>,
    /// the law this one derives from: its name and its identifier
    parent: Option<(String, [u8; 32])>,
    /// where each literal stands (not part of the law's identity)
    provenance: Provenance,
}

/// One output of a bound proportion law
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Output {
    /// an `out` line
    Scalar(f64),
    /// a `point` line
    Point([f64; 3]),
}

/// A proportion law with its parameter values fixed, and its outputs
#[derive(Debug, Clone)]
pub struct BoundProportion<'a> {
    law: &'a ProportionLaw,
    values: Vec<f64>,
    /// the parameters bind was given a value for (their defaults feed nothing)
    set: Vec<bool>,
    outputs: Vec<Output>,
}

const RESERVED: [&str; 1] = ["pi"];

fn is_name(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
}

fn number(s: &str) -> Option<f64> {
    let v: f64 = s.parse().ok()?;
    let plain = s
        .bytes()
        .all(|c| c.is_ascii_digit() || matches!(c, b'.' | b'-'));
    (plain && v.is_finite()).then_some(v)
}

/// The 1-based byte column of `part` in `raw`; an error when `part` is not a slice of `raw` (a
/// column must never be guessed)
fn column(line: usize, raw: &str, part: &str) -> Result<usize, ProportionLawError> {
    let start = raw.as_ptr() as usize;
    let at = part.as_ptr() as usize;
    if at < start || at + part.len() > start + raw.len() {
        return Err(err(line, "internal: a literal outside its line"));
    }
    Ok(at - start + 1)
}

/// A literal of the line `raw` (`part` a slice of it)
fn literal(
    source: &str,
    line: usize,
    raw: &str,
    part: &str,
    value: f64,
    role: LiteralRole,
    of: &str,
) -> Result<Literal, ProportionLawError> {
    Ok(Literal {
        id: LiteralId {
            source: source.to_owned(),
            line,
            col: column(line, raw, part)?,
        },
        value,
        role,
        of: of.to_owned(),
    })
}

/// The literals of an expression text `text` (a slice of the line `raw`)
fn expr_literals(
    source: &str,
    line: usize,
    raw: &str,
    text: &str,
    role: LiteralRole,
    of: &str,
) -> Result<Vec<Literal>, ProportionLawError> {
    let at = column(line, raw, text)?;
    Ok(LawExpr::number_tokens(text)
        .map_err(|e| err(line, format!("`{}`: {e}", text.trim())))?
        .into_iter()
        .map(|(k, value)| Literal {
            id: LiteralId {
                source: source.to_owned(),
                line,
                col: at + k,
            },
            value,
            role,
            of: of.to_owned(),
        })
        .collect())
}

fn expr(line: usize, text: &str) -> Result<LawExpr, ProportionLawError> {
    LawExpr::parse(text).map_err(|e| err(line, format!("`{}`: {e}", text.trim())))
}

/// The three expressions of `(a, b, c)`, split at the commas outside any parentheses
fn triple(line: usize, text: &str) -> Result<[&str; 3], ProportionLawError> {
    let t = text.trim();
    let inner = t
        .strip_prefix('(')
        .and_then(|r| r.strip_suffix(')'))
        .ok_or_else(|| err(line, "`point <name> = (<expr>, <expr>, <expr>)` expected"))?;
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0i32, 0usize);
    for (k, c) in inner.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(&inner[start..k]);
                start = k + 1;
            }
            _ => {}
        }
        if depth < 0 {
            return Err(err(line, "unbalanced parentheses"));
        }
    }
    parts.push(&inner[start..]);
    <[&str; 3]>::try_from(parts)
        .map_err(|p| err(line, format!("a point has 3 coordinates, not {}", p.len())))
}

impl ProportionLaw {
    /// Reads a proportion law file
    ///
    /// # Errors
    ///
    /// [`ProportionLawError`] naming the line: not `kind proportion`, an unknown line, a name
    /// declared twice or reserved, a parameter whose default is outside its range, a `let`
    /// after an output, an expression that does not parse or names something not declared
    /// before it, a point without three coordinates, no output, more lines, parameters, lets
    /// or outputs than the limits, or outputs that are not finite with the defaults
    /// A law with a `derive` line is refused here (it needs the law it derives from): read it
    /// with [`ProportionLaw::from_file_with`]
    pub fn from_file(text: &str) -> Result<Self, ProportionLawError> {
        Self::from_file_with(text, &[])
    }

    /// The law a file derives from, as its `derive` line names it: (law name, file), so a
    /// caller knows what to read before [`ProportionLaw::from_file_with`]
    #[must_use]
    pub fn derives_from(text: &str) -> Option<(String, String)> {
        let line = text
            .lines()
            .map(str::trim)
            .filter(|t| !t.is_empty() && !t.starts_with('#'))
            .nth(2)?;
        let w: Vec<&str> = line.split_whitespace().collect();
        match w[..] {
            ["derive", n, f] => Some((n.to_owned(), f.to_owned())),
            _ => None,
        }
    }

    /// Reads a proportion law file, given the laws a `derive` line may name (by name)
    ///
    /// # Errors
    ///
    /// The errors of [`ProportionLaw::from_file`], and for a derived law: the `derive` line not
    /// right after `kind`, a law that is not given or has another name, a law deriving from
    /// itself, a `let` that reads a name turned into a parameter, a redefined `let` or output
    pub fn from_file_with(text: &str, laws: &[(&str, &Self)]) -> Result<Self, ProportionLawError> {
        Self::from_file_with_source(text, "", laws)
    }

    /// [`ProportionLaw::from_file_with`], recording where each numeric literal stands under the
    /// label `source` (a path relative to the laws' directory, say), so a reader can ask which
    /// literals feed a value ([`BoundProportion::feeding`]) and which a derived law shadowed
    /// ([`ProportionLaw::shadowed`]); the law itself (values, identifier, equality) is the same as
    /// from [`ProportionLaw::from_file_with`]
    ///
    /// # Errors
    ///
    /// The errors of [`ProportionLaw::from_file_with`]
    #[allow(clippy::too_many_lines)] // one arm per kind of line, in file order
    pub fn from_file_with_source(
        text: &str,
        source: &str,
        laws: &[(&str, &Self)],
    ) -> Result<Self, ProportionLawError> {
        let mut prov = Provenance::default();
        let mut name = None;
        let mut kind = false;
        let mut params: Vec<ProportionParam> = Vec::new();
        let mut groups: Vec<KnobGroup> = Vec::new();
        let mut lets: Vec<(String, LawExpr)> = Vec::new();
        let mut outputs: Vec<(String, Vec<LawExpr>)> = Vec::new();
        let mut requires: Vec<(String, [LawExpr; 2])> = Vec::new();
        let mut parent: Option<(String, [u8; 32])> = None;
        // the derived-from law's names: restated parameters (once each) and lines it owns
        let mut inherited_params: Vec<String> = Vec::new();
        let mut inherited_lines: Vec<String> = Vec::new();
        let mut first_line_after_kind = false;
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() > MAX_LINES {
            return Err(err(0, format!("more than {MAX_LINES} lines")));
        }
        for (k, raw) in lines.iter().enumerate() {
            let line = k + 1;
            if raw.chars().any(|c| c.is_control() && c != '\t') {
                return Err(err(line, "a control character"));
            }
            let t = raw.trim();
            if t.is_empty() || t.starts_with('#') {
                continue;
            }
            let (word, rest) = t.split_once(' ').map_or((t, ""), |(w, r)| (w, r.trim()));
            if name.is_none() {
                if word != "law" || !is_name(rest) {
                    return Err(err(line, "the first line is `law <name>`"));
                }
                name = Some(rest.to_owned());
                continue;
            }
            if !kind {
                if t != "kind proportion" {
                    return Err(err(line, "the second line is `kind proportion`"));
                }
                kind = true;
                first_line_after_kind = true;
                continue;
            }
            let after_kind = std::mem::replace(&mut first_line_after_kind, false);
            if !LINE_WORDS.contains(&word) {
                return Err(err(line, format!("unknown line `{word}`")));
            }
            if word == "derive" {
                let w: Vec<&str> = rest.split_whitespace().collect();
                let [p, _file] = w[..] else {
                    return Err(err(line, "`derive <law> <file>` expected"));
                };
                if !after_kind {
                    return Err(err(
                        line,
                        "`derive` is the line right after `kind proportion`",
                    ));
                }
                if Some(p) == name.as_deref() {
                    return Err(err(line, "a law does not derive from itself"));
                }
                let Some((_, from)) = laws.iter().find(|(n, _)| *n == p) else {
                    return Err(err(
                        line,
                        format!(
                            "derives from `{p}`, which is not given (read it with from_file_with)"
                        ),
                    ));
                };
                if from.name != p {
                    return Err(err(
                        line,
                        format!("the law given as `{p}` is named `{}`", from.name),
                    ));
                }
                params.clone_from(&from.params);
                prov = from.provenance.clone();
                lets = from
                    .lets
                    .iter()
                    .map(|l| (l.name.clone(), l.exprs[0].clone()))
                    .collect();
                outputs = from
                    .outputs
                    .iter()
                    .map(|o| (o.name.clone(), o.exprs.clone()))
                    .collect();
                requires = from
                    .requires
                    .iter()
                    .map(|r| (r.text.clone(), r.exprs.clone()))
                    .collect();
                inherited_params = params.iter().map(|q| q.name.clone()).collect();
                inherited_lines = lets
                    .iter()
                    .map(|(n, _)| n.clone())
                    .chain(outputs.iter().map(|(n, _)| n.clone()))
                    .collect();
                parent = Some((p.to_owned(), from.law_id()));
                continue;
            }
            let taken = |n: &str,
                         params: &[ProportionParam],
                         lets: &[(String, LawExpr)],
                         outputs: &[(String, Vec<LawExpr>)]| {
                RESERVED.contains(&n)
                    || params.iter().any(|p| p.name == n)
                    || lets.iter().any(|(l, _)| l == n)
                    || outputs.iter().any(|(o, _)| o == n)
            };
            match word {
                "claim" | "source" => {}
                "group" => {
                    let Some((g, members)) = rest.split_once(':') else {
                        return Err(err(line, "`group <name>: <param> <param> …` expected"));
                    };
                    let g = g.trim();
                    if !is_name(g) {
                        return Err(err(line, format!("`{g}` is not a group name")));
                    }
                    let member: Vec<String> =
                        members.split_whitespace().map(str::to_owned).collect();
                    if member.is_empty() {
                        return Err(err(line, format!("an empty member of the group `{g}`")));
                    }
                    for n in &member {
                        if !params.iter().any(|q| &q.name == n) {
                            return Err(err(
                                line,
                                format!("`{n}` in the group `{g}` is not a declared parameter"),
                            ));
                        }
                        let in_member = member.iter().filter(|m| *m == n).count() > 1;
                        if in_member
                            || groups
                                .iter()
                                .flat_map(|k| k.members.iter().flatten())
                                .any(|m| m == n)
                        {
                            return Err(err(line, format!("`{n}` is in two group members")));
                        }
                    }
                    match groups.iter_mut().find(|k| k.name == g) {
                        Some(k) if k.members[0].len() != member.len() => {
                            return Err(err(
                                line,
                                format!(
                                    "the members of the group `{g}` differ in length ({} and {})",
                                    k.members[0].len(),
                                    member.len()
                                ),
                            ));
                        }
                        Some(k) => k.members.push(member),
                        None => groups.push(KnobGroup {
                            name: g.to_owned(),
                            members: vec![member],
                        }),
                    }
                }
                "param" => {
                    let w: Vec<&str> = rest.split_whitespace().collect();
                    let [n, "number", "=", d, "range", lo, hi] = w[..] else {
                        return Err(err(
                            line,
                            "`param <name> number = <default> range <lo> <hi>` expected",
                        ));
                    };
                    let restated = inherited_params.iter().position(|q| q == n);
                    let promoted = lets
                        .iter()
                        .position(|(l, _)| l == n)
                        .filter(|_| inherited_lines.iter().any(|q| q == n));
                    if !is_name(n)
                        || (restated.is_none()
                            && promoted.is_none()
                            && taken(n, &params, &lets, &outputs))
                    {
                        return Err(err(line, format!("`{n}` is reserved or declared twice")));
                    }
                    let (Some(d), Some(lo), Some(hi)) = (number(d), number(lo), number(hi)) else {
                        return Err(err(line, "a parameter's numbers are plain decimals"));
                    };
                    if !(lo <= d && d <= hi) {
                        return Err(err(line, "the default is outside the range"));
                    }
                    let found = [
                        literal(source, line, raw, w[3], d, LiteralRole::Default, n)?,
                        literal(source, line, raw, w[5], lo, LiteralRole::Range, n)?,
                        literal(source, line, raw, w[6], hi, LiteralRole::Range, n)?,
                    ];
                    let param = ProportionParam {
                        name: n.to_owned(),
                        default: d,
                        lo,
                        hi,
                    };
                    if let Some(k) = restated {
                        // restated once: its own default and range, in the parameter's place
                        inherited_params.remove(k);
                        let at = params.iter().position(|q| q.name == n).unwrap_or_default();
                        params[at] = param;
                        let old = std::mem::replace(&mut prov.params[at], found);
                        prov.shadowed
                            .extend(old.into_iter().map(|literal| Shadowed {
                                literal,
                                by: (source.to_owned(), line),
                            }));
                        continue;
                    }
                    if let Some(k) = promoted {
                        // only a let that reads no name: turning it into a parameter cuts no
                        // dependency of the law it derives from
                        if lets[k].1.compile_named(&[]).is_err() {
                            return Err(err(line, format!("`{n}` is a let that reads other names: it cannot become a parameter")));
                        }
                        lets.remove(k);
                        let old = prov.lets.remove(k);
                        prov.shadowed
                            .extend(old.into_iter().map(|literal| Shadowed {
                                literal,
                                by: (source.to_owned(), line),
                            }));
                        inherited_lines.retain(|q| q != n);
                    }
                    if params.len() == MAX_PARAMS {
                        return Err(err(line, format!("more than {MAX_PARAMS} parameters")));
                    }
                    params.push(param);
                    prov.params.push(found);
                }
                "let" | "out" | "point" => {
                    let Some((n, e)) = rest.split_once('=') else {
                        return Err(err(line, format!("`{word} <name> = ...` expected")));
                    };
                    let n = n.trim();
                    if inherited_lines.iter().any(|q| q == n) {
                        return Err(err(line, format!("`{n}` is a line of the law this one derives from: it is not redefined")));
                    }
                    if !is_name(n) || taken(n, &params, &lets, &outputs) {
                        return Err(err(line, format!("`{n}` is reserved or declared twice")));
                    }
                    let texts: Vec<&str> = if word == "point" {
                        triple(line, e)?.to_vec()
                    } else {
                        vec![e]
                    };
                    let mut names: Vec<&str> = RESERVED.to_vec();
                    names.extend(params.iter().map(|p| p.name.as_str()));
                    names.extend(lets.iter().map(|(l, _)| l.as_str()));
                    let mut exprs = Vec::new();
                    let mut found = Vec::new();
                    for text in texts {
                        let e = expr(line, text)?;
                        e.compile_named(&names)
                            .map_err(|e| err(line, e.to_string()))?;
                        exprs.push(e);
                        found.extend(expr_literals(
                            source,
                            line,
                            raw,
                            text,
                            LiteralRole::Expr,
                            n,
                        )?);
                    }
                    if word == "let" {
                        if !outputs.is_empty() {
                            return Err(err(line, "`let` comes before `out` and `point`"));
                        }
                        if lets.len() == MAX_LETS {
                            return Err(err(line, format!("more than {MAX_LETS} `let` lines")));
                        }
                        lets.push((n.to_owned(), exprs.remove(0)));
                        prov.lets.push(found);
                    } else {
                        if outputs.len() == MAX_OUTPUTS {
                            return Err(err(line, format!("more than {MAX_OUTPUTS} outputs")));
                        }
                        outputs.push((n.to_owned(), exprs));
                        prov.outputs.push(found);
                    }
                }
                "require" => {
                    let Some((l, r)) = rest.split_once("<=") else {
                        return Err(err(line, "`require <expr> <= <expr>` expected"));
                    };
                    let mut names: Vec<&str> = RESERVED.to_vec();
                    names.extend(params.iter().map(|p| p.name.as_str()));
                    names.extend(lets.iter().map(|(l, _)| l.as_str()));
                    let (lt, rt) = (l, r);
                    let (l, r) = (expr(line, l)?, expr(line, r)?);
                    for e in [&l, &r] {
                        e.compile_named(&names)
                            .map_err(|e| err(line, e.to_string()))?;
                    }
                    let text = format!(
                        "{} <= {}",
                        rest.split_once("<=").map_or("", |x| x.0).trim(),
                        rest.split_once("<=").map_or("", |x| x.1).trim()
                    );
                    let mut found =
                        expr_literals(source, line, raw, lt, LiteralRole::Guard, &text)?;
                    found.extend(expr_literals(
                        source,
                        line,
                        raw,
                        rt,
                        LiteralRole::Guard,
                        &text,
                    )?);
                    prov.requires.push(found);
                    requires.push((text, [l, r]));
                }
                _ => return Err(err(line, format!("unknown line `{word}`"))),
            }
        }
        let name = name.ok_or_else(|| err(0, "empty (no `law <name>` line)"))?;
        if !kind {
            return Err(err(0, "not a proportion law (no `kind proportion`)"));
        }
        if outputs.is_empty() {
            return Err(err(0, "no `out` or `point` line"));
        }
        let mut names: Vec<&str> = RESERVED.to_vec();
        names.extend(params.iter().map(|p| p.name.as_str()));
        let compile =
            |exprs: &[LawExpr], names: &[&str]| -> Result<Vec<CompiledExpr>, ProportionLawError> {
                exprs
                    .iter()
                    .map(|e| e.compile_named(names).map_err(|e| err(0, e.to_string())))
                    .collect()
            };
        let mut compiled_lets = Vec::new();
        for (n, e) in &lets {
            let exprs = vec![e.clone()];
            let codes = compile(&exprs, &names)?;
            compiled_lets.push(Line {
                name: n.clone(),
                exprs,
                codes,
            });
            names.push(n);
        }
        let mut compiled_requires = Vec::new();
        for (text, exprs) in requires {
            // a require reads the parameters and every let (a let it reads may be a promoted name)
            let codes = compile(&exprs, &names)?;
            compiled_requires.push(Require { text, exprs, codes });
        }
        let mut compiled_outputs = Vec::new();
        for (n, exprs) in outputs {
            let codes = compile(&exprs, &names)?;
            compiled_outputs.push(Line {
                name: n,
                exprs,
                codes,
            });
        }
        let law = Self {
            name,
            params,
            groups,
            lets: compiled_lets,
            outputs: compiled_outputs,
            requires: compiled_requires,
            parent,
            provenance: prov,
        };
        // the defaults must give finite outputs, so a law that reads always has one instance
        law.bind(&[])
            .map_err(|e| err(0, format!("with the default parameters: {e}")))?;
        Ok(law)
    }

    /// The law's name
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The `group` lines: unordered sets of parameter tuples, in file order
    #[must_use]
    pub fn groups(&self) -> &[KnobGroup] {
        &self.groups
    }

    /// Every literal that feeds or guards the law (the shadowed ones apart, see
    /// [`ProportionLaw::shadowed`]), ordered by where it stands; labelled only when the law was
    /// read with [`ProportionLaw::from_file_with_source`]
    #[must_use]
    // ALLOW-UNWIRED: consumer outside this workspace: literal read record, key lol-provenance-consumer
    pub fn literals(&self) -> Vec<Literal> {
        let p = &self.provenance;
        let mut all: Vec<Literal> = p
            .params
            .iter()
            .flat_map(|x| x.iter().cloned())
            .chain(p.lets.iter().flatten().cloned())
            .chain(p.outputs.iter().flatten().cloned())
            .chain(p.requires.iter().flatten().cloned())
            .collect();
        all.sort_by(|a, b| a.id.cmp(&b.id));
        all
    }

    /// The literals a derived law shadowed: the default and range of a restated parameter, the
    /// constants of a `let` turned into a parameter (along the whole `derive` chain)
    #[must_use]
    // ALLOW-UNWIRED: consumer outside this workspace: literal read record, key lol-provenance-consumer
    pub fn shadowed(&self) -> &[Shadowed] {
        &self.provenance.shadowed
    }

    /// The declared parameters, in file order
    #[must_use]
    pub fn params(&self) -> &[ProportionParam] {
        &self.params
    }

    /// The `require` lines, each as `<left> <= <right>` (a derived law's start with those of
    /// the law it derives from)
    pub fn requires(&self) -> impl Iterator<Item = &str> {
        self.requires.iter().map(|r| r.text.as_str())
    }

    /// The name of the law this one derives from
    #[must_use]
    pub fn derived_from(&self) -> Option<&str> {
        self.parent.as_ref().map(|(n, _)| n.as_str())
    }

    /// The names of the outputs, in file order
    pub fn output_names(&self) -> impl Iterator<Item = &str> {
        self.outputs.iter().map(|o| o.name.as_str())
    }

    /// The identifier of the law: its kind, [`PROPORTION_SEMANTICS_ID`], its name, every
    /// parameter (name, default, range) and every expression as a tree (spelling and spacing
    /// do not count; notes and comments are not in it)
    #[must_use]
    pub fn law_id(&self) -> [u8; 32] {
        self.law_id_under(&PROPORTION_SEMANTICS_ID)
    }

    fn law_id_under(&self, semantics: &[u8; 32]) -> [u8; 32] {
        let mut h = LawIdHasher::new(PROPORTION_LAW_KIND, semantics)
            .str(&self.name)
            .u64(self.params.len() as u64);
        for p in &self.params {
            h = h.str(&p.name).f64(p.default).f64(p.lo).f64(p.hi);
        }
        h = h.u64(self.lets.len() as u64);
        for l in &self.lets {
            h = l.exprs[0].hash_into(h.str(&l.name));
        }
        h = h.u64(self.outputs.len() as u64);
        for o in &self.outputs {
            h = h.str(&o.name);
            for e in &o.exprs {
                h = e.hash_into(h);
            }
        }
        // only a law that has them hashes requires and the law it derives from, so the
        // identifier of a law without them is the one it had before these lines existed
        if !self.requires.is_empty() {
            h = h.str("require").u64(self.requires.len() as u64);
            for r in &self.requires {
                h = r.exprs[1].hash_into(r.exprs[0].hash_into(h));
            }
        }
        if let Some((n, id)) = &self.parent {
            h = h.str("derive").str(n).bytes(id);
        }
        // likewise only a law with group lines hashes them: they change what counts as the same
        // instance, so they are part of the law
        if !self.groups.is_empty() {
            h = h.str("group").u64(self.groups.len() as u64);
            for g in &self.groups {
                h = h.str(&g.name).u64(g.members.len() as u64);
                for m in &g.members {
                    h = h.u64(m.len() as u64);
                    for n in m {
                        h = h.str(n);
                    }
                }
            }
        }
        h.finish()
    }

    /// The law with parameter values and its outputs: each named value must be declared,
    /// given once and in its range; the others take their defaults
    ///
    /// # Errors
    ///
    /// [`SampleError::UnknownParam`], [`SampleError::RepeatedParam`],
    /// [`SampleError::ParamOutOfRange`], [`SampleError::NonFinite`] naming the `let` or
    /// output whose value is not finite, or [`SampleError::Refused`] naming the first `require`
    /// that does not hold
    pub fn bind(&self, values: &[(&str, f64)]) -> Result<BoundProportion<'_>, SampleError> {
        let mut vals: Vec<f64> = self.params.iter().map(|p| p.default).collect();
        let mut seen = vec![false; self.params.len()];
        for (n, v) in values {
            let Some(j) = self.params.iter().position(|p| p.name == *n) else {
                return Err(SampleError::UnknownParam((*n).to_owned()));
            };
            if seen[j] {
                return Err(SampleError::RepeatedParam((*n).to_owned()));
            }
            seen[j] = true;
            let p = &self.params[j];
            if !(v.is_finite() && p.lo <= *v && *v <= p.hi) {
                return Err(SampleError::ParamOutOfRange {
                    name: p.name.clone(),
                });
            }
            vals[j] = *v;
        }
        let mut slots = vec![std::f64::consts::PI];
        slots.extend_from_slice(&vals);
        // the evaluator refuses a value that is not finite (it never returns one)
        let finite = |name: &str, v: Result<f64, _>| -> Result<f64, SampleError> {
            v.map_err(|_| SampleError::NonFinite {
                name: name.to_owned(),
            })
        };
        for l in &self.lets {
            let v = finite(&l.name, l.codes[0].eval(&slots))?;
            slots.push(v);
        }
        for r in &self.requires {
            let a = finite(&r.text, r.codes[0].eval(&slots))?;
            let b = finite(&r.text, r.codes[1].eval(&slots))?;
            if a > b {
                return Err(SampleError::Refused {
                    require: r.text.clone(),
                    values: format!("{a} > {b}"),
                });
            }
        }
        let mut outputs = Vec::with_capacity(self.outputs.len());
        for o in &self.outputs {
            let mut xs = [0.0; 3];
            for (x, c) in xs.iter_mut().zip(&o.codes) {
                *x = finite(&o.name, c.eval(&slots))?;
            }
            outputs.push(if o.codes.len() == 3 {
                Output::Point(xs)
            } else {
                Output::Scalar(xs[0])
            });
        }
        Ok(BoundProportion {
            law: self,
            values: vals,
            set: seen,
            outputs,
        })
    }
}

impl BoundProportion<'_> {
    /// The literals that feed the value of `name` (a parameter, `let`, `out` or `point`): the
    /// constants of its line and, through every name it reads, of the lines and parameter
    /// defaults behind it; a parameter bind was given a value for contributes nothing (its default
    /// is shadowed at run time, see [`BoundProportion::bound_defaults`]); `None` for an unknown
    /// name. Ordered by where they stand, each once
    #[must_use]
    // ALLOW-UNWIRED: consumer outside this workspace: literal read record, key lol-provenance-consumer
    pub fn feeding(&self, name: &str) -> Option<Vec<Literal>> {
        let law = self.law;
        let p = &law.provenance;
        let known = law.params.iter().any(|q| q.name == name)
            || law.lets.iter().any(|l| l.name == name)
            || law.outputs.iter().any(|o| o.name == name);
        if !known {
            return None;
        }
        let mut seen = BTreeSet::new();
        let mut out: Vec<Literal> = Vec::new();
        let mut stack = vec![name.to_owned()];
        while let Some(n) = stack.pop() {
            if !seen.insert(n.clone()) {
                continue;
            }
            if let Some(j) = law.params.iter().position(|q| q.name == n) {
                if !self.set[j] {
                    out.push(p.params[j][0].clone());
                }
                continue;
            }
            let line = law
                .lets
                .iter()
                .position(|l| l.name == n)
                .map(|k| (&law.lets[k], &p.lets[k]))
                .or_else(|| {
                    law.outputs
                        .iter()
                        .position(|o| o.name == n)
                        .map(|k| (&law.outputs[k], &p.outputs[k]))
                });
            if let Some((l, lits)) = line {
                out.extend(lits.iter().cloned());
                for e in &l.exprs {
                    stack.extend(e.identifiers());
                }
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out.dedup_by(|a, b| a.id == b.id);
        Some(out)
    }

    /// The defaults of the parameters bind was given a value for: shadowed at run time, they feed
    /// nothing
    #[must_use]
    // ALLOW-UNWIRED: consumer outside this workspace: literal read record, key lol-provenance-consumer
    pub fn bound_defaults(&self) -> Vec<Literal> {
        self.law
            .provenance
            .params
            .iter()
            .zip(&self.set)
            .filter(|(_, s)| **s)
            .map(|(l, _)| l[0].clone())
            .collect()
    }

    /// The value of every parameter, in the law's declared order
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Every output with its name, in file order
    pub fn outputs(&self) -> impl Iterator<Item = (&str, Output)> {
        self.law
            .outputs
            .iter()
            .map(|o| o.name.as_str())
            .zip(self.outputs.iter().copied())
    }

    /// The `out` line of this name
    #[must_use]
    pub fn scalar(&self, name: &str) -> Option<f64> {
        self.outputs().find_map(|(n, o)| match o {
            Output::Scalar(v) if n == name => Some(v),
            _ => None,
        })
    }

    /// The `point` line of this name
    #[must_use]
    pub fn point(&self, name: &str) -> Option<[f64; 3]> {
        self.outputs().find_map(|(n, o)| match o {
            Output::Point(p) if n == name => Some(p),
            _ => None,
        })
    }
}

/// The law the first proportion pin evaluates: a parameter, lets, a scalar and a point that
/// read the expression functions
pub const PROPORTION_PROBE_LAW: &str = "law proportion_probe
kind proportion
param a number = 0.3 range 0.1 0.9
param b number = 2 range 1 4
let c = a * b - 0.125
let d = sqrt(c * c + 1)
out e = c / d
out f = atan2(a, b) + exp(-a) - pi / 7
point g = (a, max(c, 0.25) ^ 2, min(d, b) - 0.5 * a)
";

/// The measured value of every pin of [`PROPORTION_SEMANTICS_PINS`]
///
/// # Panics
///
/// If [`PROPORTION_PROBE_LAW`] does not read (the oracle reads it first)
#[must_use]
pub fn proportion_semantics_fingerprints() -> Vec<(&'static str, [u8; 32])> {
    use sha2::{Digest as _, Sha256};
    let law = ProportionLaw::from_file(PROPORTION_PROBE_LAW).expect("the probe law reads");
    let mut h = Sha256::new();
    for a in [0.1, 0.3, 0.5, 0.9] {
        for b in [1.0, 2.0, 3.5] {
            let bound = law.bind(&[("a", a), ("b", b)]).expect("the probe binds");
            for (n, o) in bound.outputs() {
                h.update(n.as_bytes());
                match o {
                    Output::Scalar(v) => {
                        h.update([0]);
                        h.update(v.to_bits().to_le_bytes());
                    }
                    Output::Point(p) => {
                        h.update([1]);
                        for v in p {
                            h.update(v.to_bits().to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    vec![
        (PROPORTION_SEMANTICS_PINS[0].0, h.finalize().into()),
        (
            PROPORTION_SEMANTICS_PINS[1].0,
            crate::research_law::expression_functions_fingerprint(),
        ),
    ]
}

/// The fold of the measured pins (what [`PROPORTION_SEMANTICS_ID`] must equal)
#[must_use]
pub fn measured_proportion_semantics_id() -> [u8; 32] {
    fold_semantics_pins(&proportion_semantics_fingerprints())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The identifier moves with the proportion semantics
    #[test]
    fn the_identifier_moves_with_the_proportion_semantics() {
        let law = ProportionLaw::from_file(PROPORTION_PROBE_LAW).unwrap();
        assert_eq!(law.law_id(), law.law_id_under(&PROPORTION_SEMANTICS_ID));
        let mut other = PROPORTION_SEMANTICS_ID;
        other[0] ^= 1;
        assert_ne!(law.law_id_under(&other), law.law_id());
    }

    #[test]
    fn a_column_outside_its_line_is_an_error() {
        let text = String::from("param a number = 2 range 1 3\nother");
        let (raw, rest) = text.split_once('\n').unwrap();
        assert_eq!(column(7, raw, &raw[17..18]).unwrap(), 18);
        assert_eq!(column(7, raw, raw).unwrap(), 1);
        assert_eq!(column(7, raw, &raw[raw.len()..]).unwrap(), raw.len() + 1);
        let e = column(7, raw, rest).unwrap_err();
        assert_eq!(e.line, 7);
        let other = String::from("2");
        assert!(column(7, raw, &other).is_err());
    }
}
