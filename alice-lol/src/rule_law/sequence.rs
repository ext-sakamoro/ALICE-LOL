//! Sequence laws (`kind sequence`, conformance/TASK.md "Sequence (`kind sequence`)"): rules over
//! the elements of an ordered list, each evaluated at every element.
//!
//! This module reads a sequence law ([`sequence_law_from_file`]): the typed inputs (the types of
//! `x-input` of the quantitative laws, [`InputType`]), the `over` line that names the sequence
//! and its element variable, the `rule` lines (boolean expressions with the ordered quantifiers
//! `any` / `all` over `after` / `before` / `except` / `next` / `in`), the `group` lines and the
//! `example`.
//! Every expression is typed when the file is read, as for the other rule laws: a path through a
//! field the declared type does not have, a quantifier over a variable that is not bound to the
//! sequence, a comparison of values of two types or a rule that is not a boolean makes the file
//! unreadable.
//!
//! The meaning of a law (what the rules answer for a request) is the one of the contract; the
//! reader keeps the expressions as they were written so that the answer and the identifier are
//! computed from the same tree.

use alice_zip::law_id::LawIdHasher;

use super::{
    digest_answers, err, integer_text, is_name, json_scan, law_id_start, lines, rest_after,
    rule_law_from_file, words, Answer, Edition, RuleLaw, RuleLawError, MAX_EXPRESSION_DEPTH,
    MAX_EXPRESSION_TOKENS, MAX_JSON_DEPTH, MAX_NUMERAL_CHARS, PEOPLE, SEQUENCE_LAW_KIND,
    SEQUENCE_SEMANTICS_ID, SEQUENCE_SEMANTICS_PINS,
};
use crate::law_input::{parse_json, Field, InputType, Json};

/// The whitespace a sequence law's `x-input` type refuses: every code point of Unicode's
/// `White_Space` property other than the space and the tab that separate tokens (conformance/TASK.md
/// "Sequence", the `x-input` type). The same list is `_NON_SEPARATOR_WS` in `scripts/law_rules.py`
/// (`scripts/test_law_rules.py` reads this one and compares). U+200B (zero width space) and U+FEFF
/// (byte order mark) are not `White_Space` and stay characters of a token in both readers.
const NON_SEPARATOR_WHITESPACE: &[char] = &[
    '\u{000A}', '\u{000B}', '\u{000C}', '\u{000D}', '\u{0085}', '\u{00A0}', '\u{1680}', '\u{2000}',
    '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}', '\u{2008}',
    '\u{2009}', '\u{200A}', '\u{2028}', '\u{2029}', '\u{202F}', '\u{205F}', '\u{3000}',
];

/// The words of a sequence law that are not names (conformance/TASK.md "Sequence", "Names")
const SEQUENCE_RESERVED: &[&str] = &[
    "any", "all", "after", "before", "except", "next", "in", "implies", "present", "absent", "has",
    "empty", "hard", "soft", "first", "true", "false", "and", "or", "not",
];

/// The strength of a rule: where it fails, the violation is of this strength
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    /// `hard`
    Hard,
    /// `soft`
    Soft,
}

impl Strength {
    /// The word of the law file
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Hard => "hard",
            Self::Soft => "soft",
        }
    }

    /// `hard` is stronger than `soft` (a group reports the stronger)
    const fn rank(self) -> u8 {
        match self {
            Self::Hard => 2,
            Self::Soft => 1,
        }
    }
}

/// A path: a variable (or an input) and the fields read from it, in order
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    /// The variable or input the path starts at
    pub root: String,
    /// The fields, outermost first
    pub fields: Vec<String>,
}

impl Path {
    /// The text of the path as written (`root.field.field`)
    #[must_use]
    pub fn text(&self) -> String {
        let mut s = self.root.clone();
        for f in &self.fields {
            s.push('.');
            s.push_str(f);
        }
        s
    }
}

/// A literal of an expression
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lit {
    /// `"..."`
    Text(String),
    /// ASCII digits within the integer range
    Int(i64),
    /// `true` / `false`
    Bool(bool),
}

/// The range of a quantifier
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Range {
    /// `after <u>`: the elements of the sequence after `u`
    After(String),
    /// `before <u>`: the elements of the sequence before `u`
    Before(String),
    /// `except <u>`: the elements of the sequence other than `u`
    Except(String),
    /// `next <u>`: the one element right after `u` (none when `u` is the last)
    Next(String),
    /// `in <path>`: the elements of a list field
    In(Path),
}

/// An expression of a `rule` line
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqExpr {
    /// A literal
    Lit(Lit),
    /// A path to a field (or a variable / input itself)
    Path(Path),
    /// `present(<path>)`
    Present(Path),
    /// `absent(<path>)`
    Absent(Path),
    /// `has(<path>, <value>)`
    Has(Path, Box<Self>),
    /// `empty(<path>)`
    Empty(Path),
    /// `a == b`
    Eq(Box<Self>, Box<Self>),
    /// `a != b`
    Ne(Box<Self>, Box<Self>),
    /// `not a`
    Not(Box<Self>),
    /// `a and b`
    And(Box<Self>, Box<Self>),
    /// `a or b`
    Or(Box<Self>, Box<Self>),
    /// `a implies b`
    Implies(Box<Self>, Box<Self>),
    /// `any <var> <range>: <body>`
    Any {
        /// The bound variable
        var: String,
        /// The range
        range: Range,
        /// The body
        body: Box<Self>,
    },
    /// `all <var> <range>: <body>`
    All {
        /// The bound variable
        var: String,
        /// The range
        range: Range,
        /// The body
        body: Box<Self>,
    },
}

/// A `rule` line
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    label: String,
    strength: Strength,
    first: bool,
    expr: SeqExpr,
}

impl Rule {
    /// The label
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Whether only the first failing element is reported (`first`)
    #[must_use]
    pub const fn first(&self) -> bool {
        self.first
    }
}

/// A `group` line
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    name: String,
    labels: Vec<String>,
}

impl Group {
    /// The group's name (what a violation of one of its rules is reported as)
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// A sequence law, read from its file (the `example` is checked when the file is read and not kept)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SequenceLaw {
    edition: Option<Edition>,
    inputs: Vec<(String, InputType)>,
    sequence: String,
    element: String,
    /// The record type of the sequence's element (the `over` input's `list of record(...)`)
    element_type: InputType,
    min: u64,
    rules: Vec<Rule>,
    groups: Vec<Group>,
}

impl SequenceLaw {
    /// The `x-input` lines: names and types, in file order
    #[must_use]
    pub fn inputs(&self) -> &[(String, InputType)] {
        &self.inputs
    }

    /// The fewest elements a request must have (`min <n>`, 1 when absent)
    #[must_use]
    pub const fn min(&self) -> u64 {
        self.min
    }

    /// The `group` lines, in file order
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The edition this law is in its rule set; `None` without an edition header
    #[must_use]
    pub const fn edition(&self) -> Option<&Edition> {
        self.edition.as_ref()
    }

    /// The answer to a request (conformance/TASK.md "Sequence", "The answer")
    ///
    /// A request without one of the `x-input` keys is an error of the request. An input that
    /// does not have its type, or a sequence with fewer than `min` elements, makes the law
    /// undecided (`compared` 0, `violations` null): a sequence law never rejects
    #[must_use]
    pub fn respond(&self, inp: &Json) -> Answer {
        if let Some((name, _)) = self.inputs.iter().find(|(n, _)| inp.get(n).is_none()) {
            return Answer::RequestError(format!("{name} missing"));
        }
        let undecided = |why: String| {
            Answer::Outputs(Json::Object(vec![
                ("compared".to_owned(), Json::Number(0.0)),
                ("violations".to_owned(), Json::Null),
                ("undecided".to_owned(), Json::Text(why)),
            ]))
        };
        for (name, ty) in &self.inputs {
            if !inp.get(name).is_some_and(|v| ty.matches(v)) {
                return undecided(format!("`{name}` does not have its type"));
            }
        }
        let seq: &[Json] = match inp.get(&self.sequence) {
            Some(Json::Array(xs)) => xs,
            _ => return undecided(format!("`{}` is not a list", self.sequence)),
        };
        if (seq.len() as u64) < self.min {
            return undecided(format!(
                "`{}` has fewer than {} elements",
                self.sequence, self.min
            ));
        }
        // the group of each rule (by index), and whether a `first` rule has reported
        let group_of: Vec<Option<usize>> = self
            .rules
            .iter()
            .map(|r| self.groups.iter().position(|g| g.labels.contains(&r.label)))
            .collect();
        let mut fired = vec![false; self.rules.len()];
        let mut violations: Vec<Json> = Vec::new();
        for (i, el) in seq.iter().enumerate() {
            let mut ev = Eval {
                seq,
                bindings: self
                    .inputs
                    .iter()
                    .filter_map(|(n, _)| inp.get(n).map(|v| (n.as_str(), v, None)))
                    .chain(std::iter::once((self.element.as_str(), el, Some(i))))
                    .collect(),
            };
            let fails: Vec<bool> = self
                .rules
                .iter()
                .enumerate()
                .map(|(j, r)| !((r.first && fired[j]) || ev.truth(&r.expr)))
                .collect();
            let mut done = vec![false; self.groups.len()];
            for (j, r) in self.rules.iter().enumerate() {
                let (name, strength) = match group_of[j] {
                    None => {
                        if !fails[j] {
                            continue;
                        }
                        (r.label.as_str(), r.strength)
                    }
                    Some(g) => {
                        if done[g] {
                            continue;
                        }
                        done[g] = true;
                        let worst = self
                            .rules
                            .iter()
                            .enumerate()
                            .filter(|(k, x)| fails[*k] && self.groups[g].labels.contains(&x.label))
                            .map(|(_, x)| x.strength)
                            .max_by_key(|st| st.rank());
                        let Some(st) = worst else { continue };
                        (self.groups[g].name.as_str(), st)
                    }
                };
                violations.push(Json::Text(format!("{i} {name} {}", strength.word())));
            }
            for (j, r) in self.rules.iter().enumerate() {
                if r.first && fails[j] {
                    fired[j] = true;
                }
            }
        }
        #[allow(clippy::cast_precision_loss, reason = "the length of a JSON array")]
        let compared = seq.len() as f64;
        Answer::Outputs(Json::Object(vec![
            ("compared".to_owned(), Json::Number(compared)),
            ("violations".to_owned(), Json::Array(violations)),
            ("undecided".to_owned(), Json::Null),
        ]))
    }

    /// The identifier of the law (the module doc of `rule_law`): the kind tag, the semantics, the
    /// edition, the inputs with their types, the `over` line, the rules and the groups
    #[must_use]
    pub fn law_id(&self) -> [u8; 32] {
        let mut h = law_id_start(
            SEQUENCE_LAW_KIND,
            "sequence",
            &SEQUENCE_SEMANTICS_ID,
            self.edition.as_ref(),
        );
        h = h.str("inputs").u64(self.inputs.len() as u64);
        for (n, ty) in &self.inputs {
            h = h.str(n).str(&ty.canonical());
        }
        h = h
            .str("over")
            .str(&self.sequence)
            .str(&self.element)
            .u64(self.min);
        h = h.str("rules").u64(self.rules.len() as u64);
        for r in &self.rules {
            h = r.expr.hash(
                h.str(&r.label)
                    .str(r.strength.word())
                    .u32(u32::from(r.first)),
            );
        }
        h = h.str("groups").u64(self.groups.len() as u64);
        for g in &self.groups {
            h = h.str(&g.name).u64(g.labels.len() as u64);
            for lb in &g.labels {
                h = h.str(lb);
            }
        }
        h.finish()
    }
}

impl Path {
    fn hash(&self, h: LawIdHasher) -> LawIdHasher {
        let mut h = h.str(&self.root).u64(self.fields.len() as u64);
        for f in &self.fields {
            h = h.str(f);
        }
        h
    }
}

impl SeqExpr {
    /// The expression folded into the identifier, as written (a tag per form)
    fn hash(&self, h: LawIdHasher) -> LawIdHasher {
        match self {
            Self::Lit(Lit::Text(t)) => h.str("text").str(t),
            #[allow(clippy::cast_sign_loss, reason = "a literal is digits, never negative")]
            Self::Lit(Lit::Int(i)) => h.str("int").u64(*i as u64),
            Self::Lit(Lit::Bool(b)) => h.str("bool").u32(u32::from(*b)),
            Self::Path(p) => p.hash(h.str("path")),
            Self::Present(p) => p.hash(h.str("present")),
            Self::Absent(p) => p.hash(h.str("absent")),
            Self::Empty(p) => p.hash(h.str("empty")),
            Self::Has(p, v) => v.hash(p.hash(h.str("has"))),
            Self::Eq(a, b) => b.hash(a.hash(h.str("=="))),
            Self::Ne(a, b) => b.hash(a.hash(h.str("!="))),
            Self::Not(a) => a.hash(h.str("not")),
            Self::And(a, b) => b.hash(a.hash(h.str("and"))),
            Self::Or(a, b) => b.hash(a.hash(h.str("or"))),
            Self::Implies(a, b) => b.hash(a.hash(h.str("implies"))),
            Self::Any { var, range, body } => body.hash(range.hash(h.str("any").str(var))),
            Self::All { var, range, body } => body.hash(range.hash(h.str("all").str(var))),
        }
    }
}

impl Range {
    fn hash(&self, h: LawIdHasher) -> LawIdHasher {
        match self {
            Self::After(u) => h.str("after").str(u),
            Self::Before(u) => h.str("before").str(u),
            Self::Except(u) => h.str("except").str(u),
            Self::Next(u) => h.str("next").str(u),
            Self::In(p) => p.hash(h.str("in")),
        }
    }
}

// ------------------------------------------------------------------ evaluation

/// A scalar a comparison sees: the text, the number or the boolean of a JSON value or a literal
#[derive(Debug, Clone, Copy, PartialEq)]
enum Scalar<'a> {
    Text(&'a str),
    Num(f64),
    Bool(bool),
}

impl<'a> Scalar<'a> {
    fn of(v: &'a Json) -> Option<Self> {
        match v {
            Json::Text(t) => Some(Self::Text(t)),
            Json::Number(x) => Some(Self::Num(*x)),
            Json::Bool(b) => Some(Self::Bool(*b)),
            Json::Null | Json::Array(_) | Json::Object(_) => None,
        }
    }
}

/// The values in scope while a rule is evaluated at one element: `(name, value, position in the
/// sequence when the name is bound to an element of it)`
struct Eval<'a> {
    seq: &'a [Json],
    bindings: Vec<(&'a str, &'a Json, Option<usize>)>,
}

impl<'a> Eval<'a> {
    fn lookup(&self, root: &str) -> Option<(&'a Json, Option<usize>)> {
        self.bindings
            .iter()
            .rev()
            .find(|(n, _, _)| *n == root)
            .map(|(_, v, i)| (*v, *i))
    }

    /// The value a path reads; `None` when an optional field is absent (or the root is not bound)
    fn path(&self, p: &Path) -> Option<&'a Json> {
        let (mut v, _) = self.lookup(&p.root)?;
        for f in &p.fields {
            v = v.get(f)?;
        }
        Some(v)
    }

    fn scalar(&mut self, e: &'a SeqExpr) -> Option<Scalar<'a>> {
        match e {
            SeqExpr::Lit(Lit::Text(t)) => Some(Scalar::Text(t)),
            #[allow(clippy::cast_precision_loss, reason = "a literal is at most 2^53 - 1")]
            SeqExpr::Lit(Lit::Int(i)) => Some(Scalar::Num(*i as f64)),
            SeqExpr::Lit(Lit::Bool(b)) => Some(Scalar::Bool(*b)),
            SeqExpr::Path(p) => self.path(p).and_then(Scalar::of),
            other => Some(Scalar::Bool(self.truth(other))),
        }
    }

    /// The elements of a range, each with its position in the sequence (none for a list field)
    fn range(&self, r: &Range) -> Vec<(&'a Json, Option<usize>)> {
        match r {
            Range::After(u) | Range::Before(u) | Range::Except(u) | Range::Next(u) => {
                let Some((_, Some(at))) = self.lookup(u) else {
                    return Vec::new();
                };
                self.seq
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| match r {
                        Range::After(_) => *i > at,
                        Range::Before(_) => *i < at,
                        Range::Next(_) => *i == at + 1,
                        _ => *i != at,
                    })
                    .map(|(i, v)| (v, Some(i)))
                    .collect()
            }
            Range::In(p) => match self.path(p) {
                Some(Json::Array(xs)) => xs.iter().map(|v| (v, None)).collect(),
                _ => Vec::new(),
            },
        }
    }

    fn quantify(&mut self, var: &'a str, r: &'a Range, body: &'a SeqExpr, any: bool) -> bool {
        for (v, i) in self.range(r) {
            self.bindings.push((var, v, i));
            let holds = self.truth(body);
            self.bindings.pop();
            if holds == any {
                return any;
            }
        }
        !any
    }

    /// Whether a boolean expression holds (the reader typed it as a boolean)
    fn truth(&mut self, e: &'a SeqExpr) -> bool {
        match e {
            SeqExpr::Lit(Lit::Bool(b)) => *b,
            SeqExpr::Lit(Lit::Text(_) | Lit::Int(_)) => false,
            SeqExpr::Path(p) => matches!(self.path(p), Some(Json::Bool(true))),
            SeqExpr::Present(p) => self.path(p).is_some(),
            SeqExpr::Absent(p) => self.path(p).is_none(),
            SeqExpr::Empty(p) => matches!(self.path(p), Some(Json::Array(xs)) if xs.is_empty()),
            SeqExpr::Has(p, v) => {
                let Some(Json::Array(xs)) = self.path(p) else {
                    return false;
                };
                let Some(w) = self.scalar(v) else {
                    return false;
                };
                xs.iter().any(|x| Scalar::of(x) == Some(w))
            }
            SeqExpr::Eq(a, b) => {
                let (a, b) = (self.scalar(a), self.scalar(b));
                a.is_some() && a == b
            }
            SeqExpr::Ne(a, b) => {
                let (a, b) = (self.scalar(a), self.scalar(b));
                !(a.is_some() && a == b)
            }
            SeqExpr::Not(a) => !self.truth(a),
            SeqExpr::And(a, b) => self.truth(a) && self.truth(b),
            SeqExpr::Or(a, b) => self.truth(a) || self.truth(b),
            SeqExpr::Implies(a, b) => !self.truth(a) || self.truth(b),
            SeqExpr::Any { var, range, body } => self.quantify(var, range, body, true),
            SeqExpr::All { var, range, body } => self.quantify(var, range, body, false),
        }
    }
}

/// The sequence laws this crate ships, `(name, text)`: the laws of a scene's panels under
/// `laws/scene/`, read by a consumer through [`bundled_sequence_law`] instead of a copy
pub const BUNDLED_SEQUENCE_LAWS: &[(&str, &str)] = &[
    (
        "ellipsis_recovery",
        include_str!("../../../laws/scene/ellipsis_recovery.law"),
    ),
    (
        "show_tell_split",
        include_str!("../../../laws/scene/show_tell_split.law"),
    ),
    (
        "page_turn",
        include_str!("../../../laws/scene/page_turn.law"),
    ),
    (
        "tension_absence",
        include_str!("../../../laws/scene/tension_absence.law"),
    ),
];

/// The text of the bundled sequence law named `name` (see [`BUNDLED_SEQUENCE_LAWS`]), or `None`
#[must_use]
pub fn bundled_sequence_law(name: &str) -> Option<&'static str> {
    BUNDLED_SEQUENCE_LAWS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, text)| *text)
}

/// The measured value of the pin of [`SEQUENCE_SEMANTICS_PINS`]
///
/// The answers of a law that reaches every part of the meaning: ranges at both ends, the one-element
/// range `next` (told apart from `after`), an empty list field, a group with a soft and a hard rule,
/// a `first` rule, an undecided request and an error of the request
#[must_use]
pub fn sequence_semantics_fingerprints() -> Vec<(&'static str, [u8; 32])> {
    let measured = digest_answers(
        "kind sequence\nx-input beats list of record(kind: text, tags: list of text, pause: optional integer)\n\
         over beats as b min 2\n\
         rule answered soft: has(b.tags, \"question\") implies any c after b: has(c.tags, \"answer\")\n\
         rule anywhere hard: has(b.tags, \"question\") implies any c except b: has(c.tags, \"answer\")\n\
         rule at_once soft: has(b.tags, \"question\") implies any c next b: has(c.tags, \"answer\")\n\
         group question: answered anywhere\n\
         rule set_up hard: b.kind == \"payoff\" implies any c before b: c.kind == \"setup\"\n\
         rule one_pause soft first: present(b.pause) implies all c after b: absent(c.pause)\n\
         rule tagged hard: not empty(b.tags) or b.kind == \"beat\"\n\
         rule every_tag_text hard: all t in b.tags: t != \"\"\n\
         example {\"beats\": [{\"kind\": \"setup\", \"tags\": [\"question\"]}, {\"kind\": \"payoff\", \"tags\": [\"answer\"], \"pause\": 2}]}\n",
        &[
            // the example: no violation
            r#"{"beats": [{"kind": "setup", "tags": ["question"]}, {"kind": "payoff", "tags": ["answer"], "pause": 2}]}"#,
            // the answer only before the question: soft (after is empty at the last element), the
            // payoff first: before is empty
            r#"{"beats": [{"kind": "payoff", "tags": ["answer"]}, {"kind": "setup", "tags": ["question"]}]}"#,
            // no answer anywhere: hard, the group reports once
            r#"{"beats": [{"kind": "setup", "tags": ["question"]}, {"kind": "beat", "tags": []}]}"#,
            // except leaves the element out: a question that is its own answer is not answered
            r#"{"beats": [{"kind": "setup", "tags": ["question", "answer"]}, {"kind": "beat", "tags": []}]}"#,
            // next is the one element after: an answer two elements later satisfies after, not next
            r#"{"beats": [{"kind": "setup", "tags": ["question"]}, {"kind": "beat", "tags": []}, {"kind": "payoff", "tags": ["answer"]}]}"#,
            // first: two pauses report at the first only; an empty tag list satisfies all
            r#"{"beats": [{"kind": "beat", "tags": [], "pause": 1}, {"kind": "beat", "tags": [], "pause": 1}, {"kind": "beat", "tags": [], "pause": 1}]}"#,
            // an empty text in a list field: all over the list fails
            r#"{"beats": [{"kind": "setup", "tags": [""]}, {"kind": "setup", "tags": ["x"]}]}"#,
            // undecided: fewer than min, a wrong type, a null for an optional field
            r#"{"beats": [{"kind": "setup", "tags": []}]}"#,
            r#"{"beats": [{"kind": 1, "tags": []}, {"kind": "setup", "tags": []}]}"#,
            r#"{"beats": [{"kind": "setup", "tags": [], "pause": null}, {"kind": "setup", "tags": []}]}"#,
            // keys the declaration does not name are ignored
            r#"{"beats": [{"kind": "setup", "tags": [], "extra": 1}, {"kind": "setup", "tags": []}], "other": true}"#,
            // an error of the request
            r#"{"other": 1}"#,
        ],
    );
    vec![(SEQUENCE_SEMANTICS_PINS[0].0, measured)]
}

/// Reads a sequence law file
///
/// # Errors
///
/// When the file is not a sequence law (no `kind sequence` line, or another `kind` line as well),
/// a line is none of the lines of a sequence law, a declaration is malformed or repeated, an
/// expression does not read or does not type (conformance/TASK.md "Sequence (`kind sequence`)"),
/// or the `example` is not a JSON object whose inputs have their types with at least `min`
/// elements in the sequence
pub fn sequence_law_from_file(text: &str) -> Result<SequenceLaw, RuleLawError> {
    let ls = lines(text)?;
    let is_kind = |l: &str| {
        let w = words(l);
        w.len() == 2 && w[0].0 == "kind" && w[1].0 == "sequence"
    };
    if !ls.iter().any(|(_, l)| is_kind(l)) {
        return Err(err(0, "not a sequence law (no `kind sequence` line)"));
    }
    match rule_law_from_file(text)? {
        RuleLaw::Sequence(s) => Ok(s),
        other => Err(err(
            0,
            format!("not a sequence law (read as {:?})", other.kind()),
        )),
    }
}

/// A name in scope while an expression is typed
#[derive(Debug, Clone)]
struct Bound {
    name: String,
    ty: InputType,
    /// Bound to an element of the sequence (the `over` variable, or by `after` / `before` /
    /// `except`): `after` / `before` / `except` may name it
    in_sequence: bool,
}

/// Reads the body of a sequence law (the lines after the edition header)
#[allow(clippy::too_many_lines)]
pub(super) fn read_sequence(
    ls: &[(usize, &str)],
    edition: Option<Edition>,
) -> Result<SequenceLaw, RuleLawError> {
    let mut names: Vec<String> = Vec::new();
    let mut inputs: Vec<(String, InputType)> = Vec::new();
    let mut over: Option<(usize, String, String, u64, InputType)> = None;
    let mut rule_lines: Vec<(usize, String, Strength, bool, String)> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut example: Option<(usize, Json)> = None;

    let declare = |names: &mut Vec<String>, n: usize, name: &str, what: &str| {
        if !is_name(name) || SEQUENCE_RESERVED.contains(&name) {
            return Err(err(n, format!("`{name}` is not a name ({what})")));
        }
        if names.iter().any(|x| x == name) {
            return Err(err(n, format!("`{name}` is declared twice")));
        }
        names.push(name.to_owned());
        Ok(())
    };

    for &(n, l) in ls {
        let w = words(l);
        let head = w[0].0;
        if PEOPLE.contains(&head) || head == "kind" {
            continue;
        }
        if head.starts_with("x-") {
            // a declaration is the keyword from the first column, exactly one ASCII space, and the rest
            let Some(rest) = l.strip_prefix("x-input ") else {
                return Err(err(
                    n,
                    "`x-input <name> <type>` (one `x-input` keyword, one space)",
                ));
            };
            if rest.starts_with([' ', '\t']) || rest.is_empty() {
                return Err(err(
                    n,
                    "`x-input <name> <type>` (one `x-input` keyword, one space)",
                ));
            }
            let rw = words(rest);
            let Some(&(name, at)) = rw.first() else {
                return Err(err(n, "`x-input <name> <type>`"));
            };
            if rw.len() < 2 {
                return Err(err(n, "`x-input <name> <type>`"));
            }
            declare(&mut names, n, name, "input")?;
            // the type text is tokens of this law (conformance/TASK.md "Tokens are separated by
            // spaces or tabs"), so another whitespace in it is refused here, before the type
            // grammar (whose reader is the quantitative laws') sees it
            if let Some(c) = rest[at..]
                .chars()
                .find(|c| NON_SEPARATOR_WHITESPACE.contains(c))
            {
                return Err(err(
                    n,
                    format!(
                        "x-input type: only space and tab separate tokens, found U+{:04X}",
                        c as u32
                    ),
                ));
            }
            let ty = InputType::parse(&rest[at..]).map_err(|e| err(n, e.to_string()))?;
            inputs.push((name.to_owned(), ty));
            continue;
        }
        match head {
            "over" => {
                let f: Vec<&str> = w.iter().map(|(x, _)| *x).collect();
                let (input, var, min) = match f.as_slice() {
                    ["over", input, "as", var] => (*input, *var, 1_u64),
                    ["over", input, "as", var, "min", m] => {
                        let m = integer_text(m)
                            .filter(|v| *v >= 1)
                            .ok_or_else(|| err(n, "`min <n>`: an integer of at least 1"))?;
                        #[allow(clippy::cast_sign_loss, reason = "checked to be at least 1")]
                        let m = m as u64;
                        (*input, *var, m)
                    }
                    _ => return Err(err(n, "`over <input> as <variable> [min <n>]`")),
                };
                if over.is_some() {
                    return Err(err(n, "a second `over` line"));
                }
                let Some((_, ty)) = inputs.iter().find(|(x, _)| x == input) else {
                    return Err(err(
                        n,
                        format!("`{input}` is not an `x-input` declared on an earlier line"),
                    ));
                };
                let elem = match ty {
                    InputType::List(e) if matches!(**e, InputType::Record(_)) => (**e).clone(),
                    _ => return Err(err(n, format!("`{input}` is not a `list of record(...)`"))),
                };
                declare(&mut names, n, var, "variable")?;
                over = Some((n, input.to_owned(), var.to_owned(), min, elem));
            }
            "rule" => {
                let Some(colon) = l.find(':') else {
                    return Err(err(n, "`rule <label> <hard|soft> [first]: <expression>`"));
                };
                let (before, after) = (&l[..colon], &l[colon + 1..]);
                let bw: Vec<&str> = words(before).into_iter().map(|(x, _)| x).collect();
                let (label, strength, first) = match bw.as_slice() {
                    ["rule", label, s] => (*label, *s, false),
                    ["rule", label, s, "first"] => (*label, *s, true),
                    _ => return Err(err(n, "`rule <label> <hard|soft> [first]: <expression>`")),
                };
                let strength = match strength {
                    "hard" => Strength::Hard,
                    "soft" => Strength::Soft,
                    _ => return Err(err(n, "a rule is `hard` or `soft`")),
                };
                if !is_name(label) || SEQUENCE_RESERVED.contains(&label) {
                    return Err(err(n, format!("`{label}` is not a label")));
                }
                if rule_lines.iter().any(|(_, lb, ..)| lb == label) {
                    return Err(err(n, format!("the label `{label}` is used twice")));
                }
                let body = after.trim_matches([' ', '\t']);
                if body.is_empty() {
                    return Err(err(n, "a rule has an expression after `:`"));
                }
                rule_lines.push((n, label.to_owned(), strength, first, body.to_owned()));
            }
            "group" => {
                let Some(colon) = l.find(':') else {
                    return Err(err(n, "`group <name>: <label> <label>...`"));
                };
                let (before, after) = (&l[..colon], &l[colon + 1..]);
                let bw: Vec<&str> = words(before).into_iter().map(|(x, _)| x).collect();
                let ["group", name] = bw.as_slice() else {
                    return Err(err(n, "`group <name>: <label> <label>...`"));
                };
                if !is_name(name) || SEQUENCE_RESERVED.contains(name) {
                    return Err(err(n, format!("`{name}` is not a group name")));
                }
                if groups.iter().any(|g| g.name == *name) {
                    return Err(err(n, format!("the group `{name}` is declared twice")));
                }
                let labels: Vec<String> = words(after)
                    .into_iter()
                    .map(|(x, _)| x.to_owned())
                    .collect();
                if labels.is_empty() {
                    return Err(err(n, "a group names at least one label"));
                }
                for lb in &labels {
                    if groups.iter().any(|g| g.labels.contains(lb))
                        || labels.iter().filter(|x| *x == lb).count() > 1
                    {
                        return Err(err(n, format!("the label `{lb}` is in two groups")));
                    }
                }
                groups.push(Group {
                    name: (*name).to_owned(),
                    labels,
                });
            }
            "example" => {
                let text = rest_after(l, &w, 0);
                let (longest, deepest) = json_scan(&text);
                if longest > MAX_NUMERAL_CHARS {
                    return Err(err(
                        n,
                        format!(
                            "a numeral of the example has more than {MAX_NUMERAL_CHARS} characters"
                        ),
                    ));
                }
                if deepest > MAX_JSON_DEPTH {
                    return Err(err(
                        n,
                        format!("the example nests more than {MAX_JSON_DEPTH} levels"),
                    ));
                }
                let j = (w.len() > 1)
                    .then(|| parse_json(&text).ok())
                    .flatten()
                    .filter(|j| matches!(j, Json::Object(_)));
                let (Some(j), None) = (j, &example) else {
                    return Err(err(n, "one `example <JSON object>` line"));
                };
                example = Some((n, j));
            }
            other => return Err(err(n, format!("`{other}` is not a line of a sequence law"))),
        }
    }

    let Some((_, sequence, element, min, elem_ty)) = over else {
        return Err(err(
            0,
            "a sequence law has one `over <input> as <variable>` line",
        ));
    };
    if rule_lines.is_empty() {
        return Err(err(
            0,
            "a sequence law has at least one `rule` line and one `example` line",
        ));
    }
    let Some((ex_line, ex)) = example else {
        return Err(err(
            0,
            "a sequence law has at least one `rule` line and one `example` line",
        ));
    };
    for g in &groups {
        for lb in &g.labels {
            if !rule_lines.iter().any(|(_, l, ..)| l == lb) {
                return Err(err(
                    0,
                    format!("the group `{}` names `{lb}`, which is not a rule", g.name),
                ));
            }
        }
    }

    // the scope of a rule: the inputs (by name) and the element
    let mut scope: Vec<Bound> = inputs
        .iter()
        .map(|(name, ty)| Bound {
            name: name.clone(),
            ty: ty.clone(),
            in_sequence: false,
        })
        .collect();
    scope.push(Bound {
        name: element.clone(),
        ty: elem_ty.clone(),
        in_sequence: true,
    });

    let mut rules = Vec::new();
    for (n, label, strength, first, body) in rule_lines {
        let toks = tokens(&body).map_err(|e| err(n, e))?;
        if toks.len() > MAX_EXPRESSION_TOKENS {
            return Err(err(
                n,
                format!("an expression has at most {MAX_EXPRESSION_TOKENS} tokens"),
            ));
        }
        let mut p = Parser {
            toks,
            i: 0,
            depth: 0,
            scope: scope.clone(),
            names: &names,
        };
        let (expr, ty) = p.parse().map_err(|e| err(n, e))?;
        if ty != ETy::Bool {
            return Err(err(
                n,
                format!("`{label}`: a rule is a boolean, this is {}", ty.name()),
            ));
        }
        rules.push(Rule {
            label,
            strength,
            first,
            expr,
        });
    }

    let law = SequenceLaw {
        edition,
        inputs,
        sequence,
        element,
        element_type: elem_ty,
        min,
        rules,
        groups,
    };
    if let Err(why) = law.example_has_the_inputs(&ex) {
        return Err(err(ex_line, format!("the example does not hold: {why}")));
    }
    match law.respond(&ex) {
        Answer::Outputs(o) if o.get("violations") == Some(&Json::Array(Vec::new())) => Ok(law),
        _ => Err(err(
            ex_line,
            "the example does not hold: a rule fails on it",
        )),
    }
}

impl SequenceLaw {
    /// Whether the example gives every input with its type and at least `min` elements (the
    /// shape of a request the law decides; whether the rules hold on it is the evaluation's part)
    fn example_has_the_inputs(&self, example: &Json) -> Result<(), String> {
        for (name, ty) in &self.inputs {
            let Some(v) = example.get(name) else {
                return Err(format!("no `{name}`"));
            };
            if !ty.matches(v) {
                return Err(format!("`{name}` does not have its type"));
            }
        }
        match example.get(&self.sequence) {
            Some(Json::Array(xs)) if xs.len() as u64 >= self.min => Ok(()),
            _ => Err(format!(
                "`{}` has fewer than {} elements",
                self.sequence, self.min
            )),
        }
    }
}

// ------------------------------------------------------------------ tokens

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Name(String),
    Int(i64),
    Text(String),
    Op(&'static str),
}

const OPS: &[&str] = &["==", "!=", "(", ")", ",", ".", ":"];

fn tokens(src: &str) -> Result<Vec<Tok>, String> {
    let sb = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < sb.len() {
        let ch = sb[i];
        if ch == b' ' || ch == b'\t' {
            i += 1;
        } else if ch.is_ascii_digit() {
            let j = i + sb[i..].iter().take_while(|c| c.is_ascii_digit()).count();
            let digits = &src[i..j];
            let v = integer_text(digits).ok_or_else(|| format!("integer literal `{digits}`"))?;
            out.push(Tok::Int(v));
            i = j;
        } else if ch == b'"' {
            let end = src[i + 1..]
                .find(['"', '\\'])
                .map(|at| i + 1 + at)
                .filter(|&at| sb[at] == b'"')
                .ok_or_else(|| format!("`{}`: a text literal is not closed", &src[i..]))?;
            out.push(Tok::Text(src[i + 1..end].to_owned()));
            i = end + 1;
        } else if let Some(op) = OPS.iter().find(|op| sb[i..].starts_with(op.as_bytes())) {
            out.push(Tok::Op(op));
            i += op.len();
        } else if ch.is_ascii_lowercase() {
            let j = i + sb[i..]
                .iter()
                .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || **c == b'_')
                .count();
            out.push(Tok::Name(src[i..j].to_owned()));
            i = j;
        } else {
            return Err(format!("`{src}`: unexpected `{}`", &src[i..]));
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------ typing and parsing

/// The type of an expression
#[derive(Debug, Clone, PartialEq, Eq)]
enum ETy {
    Bool,
    /// A value of an `x-input` type (a scalar, a list or a record)
    Of(InputType),
}

impl ETy {
    /// The type of a value of an `x-input` type: a `boolean` field is a boolean expression
    fn of(ty: InputType) -> Self {
        if ty == InputType::Boolean {
            Self::Bool
        } else {
            Self::Of(ty)
        }
    }

    fn name(&self) -> String {
        match self {
            Self::Bool => "a boolean".to_owned(),
            Self::Of(t) => format!("`{}`", t.canonical()),
        }
    }
}

/// Whether two values of this type are compared with `==` / `!=`
const fn comparable(t: &ETy) -> bool {
    matches!(t, ETy::Bool | ETy::Of(InputType::Text | InputType::Integer))
}

struct Parser<'a> {
    toks: Vec<Tok>,
    i: usize,
    depth: usize,
    scope: Vec<Bound>,
    names: &'a [String],
}

type Typed = (SeqExpr, ETy);

impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i)
    }

    fn is_op(&self, op: &str) -> bool {
        matches!(self.peek(), Some(Tok::Op(o)) if *o == op)
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(), Some(Tok::Name(n)) if n == w)
    }

    fn expect_op(&mut self, op: &str) -> Result<(), String> {
        if self.is_op(op) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("`{op}` is expected"))
        }
    }

    fn deeper(&mut self) -> Result<(), String> {
        self.depth += 1;
        if self.depth > MAX_EXPRESSION_DEPTH {
            return Err(format!(
                "an expression nests at most {MAX_EXPRESSION_DEPTH} levels"
            ));
        }
        Ok(())
    }

    fn parse(&mut self) -> Result<Typed, String> {
        let e = self.implies()?;
        self.peek().map_or(Ok(e), |t| {
            Err(format!("unexpected {t:?} after the expression"))
        })
    }

    fn boolean(e: &Typed, what: &str) -> Result<(), String> {
        if e.1 == ETy::Bool {
            Ok(())
        } else {
            Err(format!("{what} takes booleans, this is {}", e.1.name()))
        }
    }

    fn implies(&mut self) -> Result<Typed, String> {
        let a = self.or()?;
        if self.is_word("implies") {
            self.i += 1;
            let b = self.implies()?;
            Self::boolean(&a, "`implies`")?;
            Self::boolean(&b, "`implies`")?;
            return Ok((SeqExpr::Implies(Box::new(a.0), Box::new(b.0)), ETy::Bool));
        }
        Ok(a)
    }

    fn or(&mut self) -> Result<Typed, String> {
        let mut a = self.and()?;
        while self.is_word("or") {
            self.i += 1;
            let b = self.and()?;
            Self::boolean(&a, "`or`")?;
            Self::boolean(&b, "`or`")?;
            a = (SeqExpr::Or(Box::new(a.0), Box::new(b.0)), ETy::Bool);
        }
        Ok(a)
    }

    fn and(&mut self) -> Result<Typed, String> {
        let mut a = self.not()?;
        while self.is_word("and") {
            self.i += 1;
            let b = self.not()?;
            Self::boolean(&a, "`and`")?;
            Self::boolean(&b, "`and`")?;
            a = (SeqExpr::And(Box::new(a.0), Box::new(b.0)), ETy::Bool);
        }
        Ok(a)
    }

    fn not(&mut self) -> Result<Typed, String> {
        if self.is_word("not") {
            self.i += 1;
            self.deeper()?;
            let a = self.not()?;
            self.depth -= 1;
            Self::boolean(&a, "`not`")?;
            return Ok((SeqExpr::Not(Box::new(a.0)), ETy::Bool));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> Result<Typed, String> {
        let a = self.primary()?;
        let op = match self.peek() {
            Some(Tok::Op("==")) => Some(true),
            Some(Tok::Op("!=")) => Some(false),
            _ => None,
        };
        let Some(eq) = op else {
            return Ok(a);
        };
        self.i += 1;
        let b = self.primary()?;
        if matches!(self.peek(), Some(Tok::Op("==" | "!="))) {
            return Err("comparisons do not chain".to_owned());
        }
        if !comparable(&a.1) {
            return Err(format!("{} is not compared", a.1.name()));
        }
        if a.1 != b.1 {
            return Err(format!(
                "`==` / `!=` compare values of one type: {} and {}",
                a.1.name(),
                b.1.name()
            ));
        }
        let e = if eq {
            SeqExpr::Eq(Box::new(a.0), Box::new(b.0))
        } else {
            SeqExpr::Ne(Box::new(a.0), Box::new(b.0))
        };
        Ok((e, ETy::Bool))
    }

    fn primary(&mut self) -> Result<Typed, String> {
        let Some(tok) = self.peek().cloned() else {
            return Err("an expression ends early".to_owned());
        };
        self.i += 1;
        match tok {
            Tok::Op("(") => {
                self.deeper()?;
                let e = self.implies()?;
                self.expect_op(")")?;
                self.depth -= 1;
                Ok(e)
            }
            Tok::Int(v) => Ok((SeqExpr::Lit(Lit::Int(v)), ETy::Of(InputType::Integer))),
            Tok::Text(t) => Ok((SeqExpr::Lit(Lit::Text(t)), ETy::Of(InputType::Text))),
            Tok::Name(n) if n == "true" || n == "false" => {
                Ok((SeqExpr::Lit(Lit::Bool(n == "true")), ETy::Bool))
            }
            Tok::Name(n) if n == "any" || n == "all" => self.quantifier(n == "any"),
            Tok::Name(n) if matches!(n.as_str(), "present" | "absent" | "has" | "empty") => {
                self.call(&n)
            }
            Tok::Name(n) => {
                let path = self.path_after(n)?;
                let (ty, optional) = self.path_type(&path)?;
                if optional {
                    return Err(format!(
                        "`{}` reads an optional field: only `present` / `absent` read one",
                        path.text()
                    ));
                }
                Ok((SeqExpr::Path(path), ETy::of(ty)))
            }
            Tok::Op(o) => Err(format!("unexpected `{o}`")),
        }
    }

    /// The fields after a root name: `.f.g...`
    fn path_after(&mut self, root: String) -> Result<Path, String> {
        let mut fields = Vec::new();
        while self.is_op(".") {
            self.i += 1;
            match self.peek().cloned() {
                Some(Tok::Name(f)) => {
                    self.i += 1;
                    fields.push(f);
                }
                _ => return Err("a field name is expected after `.`".to_owned()),
            }
        }
        Ok(Path { root, fields })
    }

    /// The type of a path, and whether it reads an `optional` field (at any step)
    fn path_type(&self, path: &Path) -> Result<(InputType, bool), String> {
        let Some(b) = self.scope.iter().rev().find(|b| b.name == path.root) else {
            return Err(format!("`{}` is not in scope", path.root));
        };
        let mut ty = b.ty.clone();
        let mut optional = false;
        for f in &path.fields {
            let InputType::Record(fields) = &ty else {
                return Err(format!(
                    "`{}`: `{f}` is read from a value that is not a record",
                    path.text()
                ));
            };
            let Some(field) = fields.iter().find(|x: &&Field| x.name == *f) else {
                return Err(format!("`{}`: no field `{f}`", path.text()));
            };
            optional |= field.optional;
            ty = field.ty.clone();
        }
        Ok((ty, optional))
    }

    /// A path argument of a call, with its type and whether it reads an optional field
    fn path_arg(&mut self) -> Result<(Path, InputType, bool), String> {
        let Some(Tok::Name(n)) = self.peek().cloned() else {
            return Err("a path is expected".to_owned());
        };
        self.i += 1;
        let path = self.path_after(n)?;
        let (ty, optional) = self.path_type(&path)?;
        Ok((path, ty, optional))
    }

    fn call(&mut self, f: &str) -> Result<Typed, String> {
        self.expect_op("(")?;
        self.deeper()?;
        let (path, ty, optional) = self.path_arg()?;
        let e = match f {
            "present" | "absent" => {
                // the last field is optional, the earlier ones are not
                let last_optional = path.fields.last().is_some_and(|last| {
                    let parent = Path {
                        root: path.root.clone(),
                        fields: path.fields[..path.fields.len() - 1].to_vec(),
                    };
                    match self.path_type(&parent) {
                        Ok((InputType::Record(fs), false)) => {
                            fs.iter().any(|x| x.name == *last && x.optional)
                        }
                        _ => false,
                    }
                });
                if !last_optional {
                    return Err(format!(
                        "`{f}({})`: the last field is not `optional` (or an earlier one is)",
                        path.text()
                    ));
                }
                if f == "present" {
                    SeqExpr::Present(path)
                } else {
                    SeqExpr::Absent(path)
                }
            }
            "empty" => {
                if optional {
                    return Err(format!("`empty({})` reads an optional field", path.text()));
                }
                if !matches!(ty, InputType::List(_)) {
                    return Err(format!("`empty({})`: not a list", path.text()));
                }
                SeqExpr::Empty(path)
            }
            _ => {
                // has
                if optional {
                    return Err(format!(
                        "`has({}, ...)` reads an optional field",
                        path.text()
                    ));
                }
                let InputType::List(elem) = &ty else {
                    return Err(format!("`has({}, ...)`: not a list", path.text()));
                };
                let elem = ETy::of((**elem).clone());
                if !comparable(&elem) {
                    return Err(format!(
                        "`has({}, ...)`: a list of {} is not searched",
                        path.text(),
                        elem.name()
                    ));
                }
                self.expect_op(",")?;
                let v = self.primary()?;
                if v.1 != elem {
                    return Err(format!(
                        "`has({}, ...)`: the value is {}, the elements are {}",
                        path.text(),
                        v.1.name(),
                        elem.name()
                    ));
                }
                SeqExpr::Has(path, Box::new(v.0))
            }
        };
        self.expect_op(")")?;
        self.depth -= 1;
        Ok((e, ETy::Bool))
    }

    fn quantifier(&mut self, any: bool) -> Result<Typed, String> {
        let word = if any { "any" } else { "all" };
        let Some(Tok::Name(var)) = self.peek().cloned() else {
            return Err(format!(
                "`{word} <variable> after|before|except|next|in ...`"
            ));
        };
        self.i += 1;
        if !is_name(&var) || SEQUENCE_RESERVED.contains(&var.as_str()) {
            return Err(format!("`{var}` is not a name (variable)"));
        }
        if self.scope.iter().any(|b| b.name == var) || self.names.contains(&var) {
            return Err(format!("`{var}` is already bound"));
        }
        let Some(Tok::Name(kw)) = self.peek().cloned() else {
            return Err(format!("`{word} {var} after|before|except|next|in ...`"));
        };
        self.i += 1;
        let (range, ty, in_sequence) = match kw.as_str() {
            "after" | "before" | "except" | "next" => {
                let Some(Tok::Name(u)) = self.peek().cloned() else {
                    return Err(format!("`{kw} <variable>`"));
                };
                self.i += 1;
                let Some(b) = self.scope.iter().rev().find(|b| b.name == u) else {
                    return Err(format!("`{u}` is not in scope"));
                };
                if !b.in_sequence {
                    return Err(format!("`{kw} {u}`: `{u}` is not bound to the sequence"));
                }
                let ty = b.ty.clone();
                let range = match kw.as_str() {
                    "after" => Range::After(u),
                    "before" => Range::Before(u),
                    "next" => Range::Next(u),
                    _ => Range::Except(u),
                };
                (range, ty, true)
            }
            "in" => {
                let (path, ty, optional) = self.path_arg()?;
                if optional {
                    return Err(format!("`in {}` reads an optional field", path.text()));
                }
                let InputType::List(elem) = ty else {
                    return Err(format!("`in {}`: not a list", path.text()));
                };
                (Range::In(path), *elem, false)
            }
            _ => return Err(format!("`{word} {var} after|before|except|next|in ...`")),
        };
        self.expect_op(":")?;
        self.deeper()?;
        self.scope.push(Bound {
            name: var.clone(),
            ty,
            in_sequence,
        });
        let body = self.implies()?;
        self.scope.pop();
        self.depth -= 1;
        Self::boolean(&body, &format!("`{word}`"))?;
        let e = if any {
            SeqExpr::Any {
                var,
                range,
                body: Box::new(body.0),
            }
        } else {
            SeqExpr::All {
                var,
                range,
                body: Box::new(body.0),
            }
        };
        Ok((e, ETy::Bool))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table of accept / refuse cases both readers take (`tests/sequence_law_oracle.rs` reads
    /// the same file)
    const CASES: &str = include_str!("../../tests/data/sequence_law_cases.txt");

    /// The text of the one case of `table` whose header starts with `prefix`; a table with no such
    /// case or with two of them is refused (a second header with the same start would otherwise
    /// concatenate two laws into the pin)
    fn case_text_in(table: &str, prefix: &str) -> String {
        let mut out = String::new();
        let mut inside = false;
        let mut matches = 0usize;
        for line in table.lines() {
            if let Some(head) = line.strip_prefix("=== ") {
                inside = head.starts_with(prefix);
                matches += usize::from(inside);
                continue;
            }
            if inside {
                out.push_str(line);
                out.push('\n');
            }
        }
        assert!(
            matches == 1,
            "`{prefix}`: {matches} cases in the table (one expected)"
        );
        out
    }

    /// The text of the one case of the shared table whose header starts with `prefix`
    fn case_text(prefix: &str) -> String {
        case_text_in(CASES, prefix)
    }

    #[test]
    fn a_case_prefix_that_matches_two_headers_is_refused() {
        let two = "=== base: one | reads\nkind sequence\n\n=== base: two | reads\nkind sequence\n";
        let r = std::panic::catch_unwind(|| case_text_in(two, "base:"));
        let msg = r.expect_err("two matching headers must be refused");
        let msg = msg
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| msg.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap_or_default();
        assert!(msg.contains("2 cases in the table"), "{msg}");
        assert!(
            std::panic::catch_unwind(|| case_text_in(two, "other:")).is_err(),
            "a prefix matching no header must be refused"
        );
        assert_eq!(case_text_in(two, "base: two"), "kind sequence\n");
    }

    /// The tree of the base case of the table, written by hand, so the parse is pinned and not
    /// only its success
    #[test]
    fn the_tree_of_the_base_law_is_the_one_written_by_hand() {
        let law = sequence_law_from_file(&case_text("base:")).expect("the base law reads");
        assert_eq!(law.sequence, "panels");
        assert_eq!(law.element, "p");
        assert_eq!(law.min, 2);
        assert_eq!(law.inputs.len(), 2);
        assert_eq!(law.inputs[1], ("title".to_owned(), InputType::Text));
        assert!(matches!(&law.element_type, InputType::Record(fs) if fs.len() == 3));
        assert_eq!(law.rules.len(), 2);
        assert_eq!(law.groups.len(), 1);
        assert_eq!(law.groups[0].name, "causality");
        assert_eq!(
            law.groups[0].labels,
            ["contact_forward", "contact_anywhere"]
        );

        let path = |root: &str, fields: &[&str]| Path {
            root: root.to_owned(),
            fields: fields.iter().map(|f| (*f).to_owned()).collect(),
        };
        let has = |root: &str, word: &str| {
            SeqExpr::Has(
                path(root, &["beats"]),
                Box::new(SeqExpr::Lit(Lit::Text(word.to_owned()))),
            )
        };
        let forward = &law.rules[0];
        assert_eq!(forward.label, "contact_forward");
        assert_eq!(forward.strength, Strength::Soft);
        assert!(!forward.first);
        assert_eq!(
            forward.expr,
            SeqExpr::Implies(
                Box::new(has("p", "contact")),
                Box::new(SeqExpr::Any {
                    var: "q".to_owned(),
                    range: Range::After("p".to_owned()),
                    body: Box::new(has("q", "reaction")),
                }),
            )
        );
        let anywhere = &law.rules[1];
        assert_eq!(anywhere.strength, Strength::Hard);
        assert_eq!(
            anywhere.expr,
            SeqExpr::Implies(
                Box::new(has("p", "contact")),
                Box::new(SeqExpr::Any {
                    var: "q".to_owned(),
                    range: Range::Except("p".to_owned()),
                    body: Box::new(has("q", "reaction")),
                }),
            )
        );
    }
}
