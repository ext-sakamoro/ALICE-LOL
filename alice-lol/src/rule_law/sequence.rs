//! Sequence laws (`kind sequence`, conformance/TASK.md "Sequence (`kind sequence`)"): rules over
//! the elements of an ordered list, each evaluated at every element.
//!
//! This module reads a sequence law ([`sequence_law_from_file`]): the typed inputs (the types of
//! `x-input` of the quantitative laws, [`InputType`]), the `over` line that names the sequence
//! and its element variable, the `rule` lines (boolean expressions with the ordered quantifiers
//! `any` / `all` over `after` / `before` / `except` / `in`), the `group` lines and the `example`.
//! Every expression is typed when the file is read, as for the other rule laws: a path through a
//! field the declared type does not have, a quantifier over a variable that is not bound to the
//! sequence, a comparison of values of two types or a rule that is not a boolean makes the file
//! unreadable.
//!
//! The meaning of a law (what the rules answer for a request) is the one of the contract; the
//! reader keeps the expressions as they were written so that the answer and the identifier are
//! computed from the same tree.

use super::{
    err, integer_text, is_name, json_scan, lines, rest_after, words, RuleLawError,
    MAX_EXPRESSION_DEPTH, MAX_EXPRESSION_TOKENS, MAX_JSON_DEPTH, MAX_NUMERAL_CHARS, PEOPLE,
};
use crate::law_input::{parse_json, Field, InputType, Json};

/// The kind tag of a sequence law (the identifier's kind, as `PREDICATE_LAW_KIND` for a predicate)
pub const SEQUENCE_LAW_KIND: &[u8] = b"lol.law.sequence/v1";

/// The words of a sequence law that are not names (conformance/TASK.md "Sequence", "Names")
const SEQUENCE_RESERVED: &[&str] = &[
    "any", "all", "after", "before", "except", "in", "implies", "present", "absent", "has",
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

    /// The strength
    #[must_use]
    pub const fn strength(&self) -> Strength {
        self.strength
    }

    /// Whether only the first failing element is reported (`first`)
    #[must_use]
    pub const fn first(&self) -> bool {
        self.first
    }

    /// The expression
    #[must_use]
    pub const fn expr(&self) -> &SeqExpr {
        &self.expr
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

    /// The labels of its rules, in the order written
    #[must_use]
    pub fn labels(&self) -> &[String] {
        &self.labels
    }
}

/// A sequence law, read from its file
#[derive(Debug, Clone, PartialEq)]
pub struct SequenceLaw {
    inputs: Vec<(String, InputType)>,
    sequence: String,
    element: String,
    min: u64,
    rules: Vec<Rule>,
    groups: Vec<Group>,
    example: Json,
}

impl SequenceLaw {
    /// The `x-input` lines: names and types, in file order
    #[must_use]
    pub fn inputs(&self) -> &[(String, InputType)] {
        &self.inputs
    }

    /// The input the `over` line names as the sequence
    #[must_use]
    pub fn sequence(&self) -> &str {
        &self.sequence
    }

    /// The variable the rules are evaluated at (`over <input> as <variable>`)
    #[must_use]
    pub fn element(&self) -> &str {
        &self.element
    }

    /// The fewest elements a request must have (`min <n>`, 1 when absent)
    #[must_use]
    pub const fn min(&self) -> u64 {
        self.min
    }

    /// The `rule` lines, in file order
    #[must_use]
    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    /// The `group` lines, in file order
    #[must_use]
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The `example` line's JSON object
    #[must_use]
    pub const fn example(&self) -> &Json {
        &self.example
    }

    /// The type of the sequence's element (the record type of the `over` input)
    #[must_use]
    pub fn element_type(&self) -> &InputType {
        let (_, ty) = self
            .inputs
            .iter()
            .find(|(n, _)| *n == self.sequence)
            .expect("the over input is declared (checked when the file is read)");
        match ty {
            InputType::List(elem) => elem,
            _ => unreachable!("the over input is a list (checked when the file is read)"),
        }
    }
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
    let kinds: Vec<&(usize, &str)> = ls.iter().filter(|(_, l)| words(l)[0].0 == "kind").collect();
    match kinds.as_slice() {
        [(_, l)] if words(l).len() == 2 && words(l)[1].0 == "sequence" => {}
        [(n, _)] => {
            return Err(err(
                *n,
                "not a sequence law (the `kind` line is not `kind sequence`)",
            ))
        }
        [] => return Err(err(0, "not a sequence law (no `kind sequence` line)")),
        [_, (n, _), ..] => return Err(err(*n, "a rule law file has exactly one `kind` line")),
    }
    read_sequence(&ls)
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

#[allow(clippy::too_many_lines)]
fn read_sequence(ls: &[(usize, &str)]) -> Result<SequenceLaw, RuleLawError> {
    let mut names: Vec<String> = Vec::new();
    let mut inputs: Vec<(String, InputType)> = Vec::new();
    let mut over: Option<(usize, String, String, u64)> = None;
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
                if !matches!(ty, InputType::List(e) if matches!(**e, InputType::Record(_))) {
                    return Err(err(n, format!("`{input}` is not a `list of record(...)`")));
                }
                declare(&mut names, n, var, "variable")?;
                over = Some((n, input.to_owned(), var.to_owned(), min));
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

    let Some((_, sequence, element, min)) = over else {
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
    let elem_ty = match inputs.iter().find(|(x, _)| *x == sequence) {
        Some((_, InputType::List(e))) => (**e).clone(),
        _ => unreachable!("checked at the over line"),
    };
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
        ty: elem_ty,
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
        inputs,
        sequence,
        element,
        min,
        rules,
        groups,
        example: ex,
    };
    if let Err(why) = law.example_has_the_inputs() {
        return Err(err(ex_line, format!("the example does not hold: {why}")));
    }
    Ok(law)
}

impl SequenceLaw {
    /// Whether the example gives every input with its type and at least `min` elements (the
    /// shape of a request the law decides; whether the rules hold on it is the evaluation's part)
    fn example_has_the_inputs(&self) -> Result<(), String> {
        for (name, ty) in &self.inputs {
            let Some(v) = self.example.get(name) else {
                return Err(format!("no `{name}`"));
            };
            if !ty.matches(v) {
                return Err(format!("`{name}` does not have its type"));
            }
        }
        match self.example.get(&self.sequence) {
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
fn comparable(t: &ETy) -> bool {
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
        match self.peek() {
            None => Ok(e),
            Some(t) => Err(format!("unexpected {t:?} after the expression")),
        }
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
            return Err(format!("`{word} <variable> after|before|except|in ...`"));
        };
        self.i += 1;
        if !is_name(&var) || SEQUENCE_RESERVED.contains(&var.as_str()) {
            return Err(format!("`{var}` is not a name (variable)"));
        }
        if self.scope.iter().any(|b| b.name == var) || self.names.contains(&var) {
            return Err(format!("`{var}` is already bound"));
        }
        let Some(Tok::Name(kw)) = self.peek().cloned() else {
            return Err(format!("`{word} {var} after|before|except|in ...`"));
        };
        self.i += 1;
        let (range, ty, in_sequence) = match kw.as_str() {
            "after" | "before" | "except" => {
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
            _ => return Err(format!("`{word} {var} after|before|except|in ...`")),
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
