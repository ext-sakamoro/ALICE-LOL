//! 入力の読み方 — 型を持つ `x-input` と、request の JSON の読み.
//!
//! law file の `x-input <名前> <型>` が書く型と、その型に値が合うかを LOL 自身が決める
//! 実装する側 (どの言語でも) はこの規則に揃える
//!
//! ```text
//! type  := number | integer | text | list of <type> | record(<field>, <field>, ...)
//! field := <name>: <type>  |  <name>: optional <type>
//! ```
//!
//! - `number` は解析後に有限な数、`integer` はその内で整数値のもの (`3` と `3.0`)
//! - `optional` の field は欠けてよい 有る field は型に合わなければならない (`null` は欠けていない)
//! - ⚠️ **型に合わない値は入力全体が合わない** list の要素 1 つ、record の field 1 つで足りる
//!   監査ではその入力は測られていない、量の法則では拒否 ([`read`])
//!
//! 監査の量は law file の `x-metric` の式 ([`MetricExpr`]) から導く ([`measurements`]) 特定の
//! law を知る code は無い
//!
//! JSON の数は `f64` として読み、double に収まらない literal (`1e400`) は無限大になる
//! (多くの言語の parser と同じ) 無限大は `number` に合わないので、上の規則で扱われる

use std::fmt;

use sha2::{Digest, Sha256};

/// JSON の値 object の key は書かれた順に持ち、同じ key が 2 度あれば後の方を読む
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    /// `null`
    Null,
    /// `true` / `false`
    Bool(bool),
    /// 数 (`f64`、桁あふれは ±∞)
    Number(f64),
    /// 文字列
    Text(String),
    /// 配列
    Array(Vec<Self>),
    /// object (key と値の組、書かれた順)
    Object(Vec<(String, Self)>),
}

impl Json {
    /// object の key の値 (同じ key が複数あれば最後のもの) object でなければ `None`
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Self> {
        match self {
            Self::Object(kv) => kv.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
}

/// JSON text を読めなかった理由
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    /// 読めなかった位置 (byte)
    pub at: usize,
    /// 理由
    pub reason: &'static str,
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "JSON: {} at byte {}", self.reason, self.at)
    }
}

impl std::error::Error for JsonError {}

/// JSON text を読む (RFC 8259、前後の空白以外の余りは誤り)
///
/// # Errors
///
/// 文法に合わない時
pub fn parse_json(text: &str) -> Result<Json, JsonError> {
    let mut p = JsonParser {
        s: text.as_bytes(),
        i: 0,
        depth: 0,
    };
    p.ws();
    let v = p.value()?;
    p.ws();
    if p.i == p.s.len() {
        Ok(v)
    } else {
        Err(p.err("text after the value"))
    }
}

/// 入れ子の上限 (深い入力で stack を使い切らないため)
pub(crate) const MAX_DEPTH: usize = 512;

struct JsonParser<'a> {
    s: &'a [u8],
    i: usize,
    depth: usize,
}

impl JsonParser<'_> {
    const fn err(&self, reason: &'static str) -> JsonError {
        JsonError { at: self.i, reason }
    }

    fn ws(&mut self) {
        while matches!(self.s.get(self.i), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.i += 1;
        }
    }

    fn lit(&mut self, word: &[u8], v: Json) -> Result<Json, JsonError> {
        if self.s[self.i..].starts_with(word) {
            self.i += word.len();
            Ok(v)
        } else {
            Err(self.err("unknown literal"))
        }
    }

    fn value(&mut self) -> Result<Json, JsonError> {
        match self.s.get(self.i) {
            None => Err(self.err("unexpected end")),
            Some(b'n') => self.lit(b"null", Json::Null),
            Some(b't') => self.lit(b"true", Json::Bool(true)),
            Some(b'f') => self.lit(b"false", Json::Bool(false)),
            Some(b'"') => self.string().map(Json::Text),
            Some(b'[') => self.nested(Self::array),
            Some(b'{') => self.nested(Self::object),
            Some(b'-' | b'0'..=b'9') => self.number(),
            Some(_) => Err(self.err("unexpected character")),
        }
    }

    fn nested(&mut self, f: fn(&mut Self) -> Result<Json, JsonError>) -> Result<Json, JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(self.err("nested too deeply"));
        }
        self.depth += 1;
        let v = f(self);
        self.depth -= 1;
        v
    }

    fn array(&mut self) -> Result<Json, JsonError> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.s.get(self.i) == Some(&b']') {
            self.i += 1;
            return Ok(Json::Array(out));
        }
        loop {
            self.ws();
            out.push(self.value()?);
            self.ws();
            match self.s.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b']') => {
                    self.i += 1;
                    return Ok(Json::Array(out));
                }
                _ => return Err(self.err("`,` or `]` expected")),
            }
        }
    }

    fn object(&mut self) -> Result<Json, JsonError> {
        self.i += 1;
        let mut out = Vec::new();
        self.ws();
        if self.s.get(self.i) == Some(&b'}') {
            self.i += 1;
            return Ok(Json::Object(out));
        }
        loop {
            self.ws();
            if self.s.get(self.i) != Some(&b'"') {
                return Err(self.err("key expected"));
            }
            let k = self.string()?;
            self.ws();
            if self.s.get(self.i) != Some(&b':') {
                return Err(self.err("`:` expected"));
            }
            self.i += 1;
            self.ws();
            out.push((k, self.value()?));
            self.ws();
            match self.s.get(self.i) {
                Some(b',') => self.i += 1,
                Some(b'}') => {
                    self.i += 1;
                    return Ok(Json::Object(out));
                }
                _ => return Err(self.err("`,` or `}` expected")),
            }
        }
    }

    fn hex4(&mut self) -> Result<u32, JsonError> {
        let h = self
            .s
            .get(self.i..self.i + 4)
            .ok_or_else(|| self.err("short \\u escape"))?;
        let text = std::str::from_utf8(h).map_err(|_| self.err("bad \\u escape"))?;
        let v = u32::from_str_radix(text, 16).map_err(|_| self.err("bad \\u escape"))?;
        self.i += 4;
        Ok(v)
    }

    fn string(&mut self) -> Result<String, JsonError> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            while let Some(&c) = self.s.get(self.i) {
                if c == b'"' || c == b'\\' || c < 0x20 {
                    break;
                }
                self.i += 1;
            }
            out.push_str(
                std::str::from_utf8(&self.s[start..self.i]).map_err(|_| JsonError {
                    at: start,
                    reason: "not UTF-8",
                })?,
            );
            match self.s.get(self.i) {
                None => return Err(self.err("unterminated string")),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.i += 1;
                    let e = *self
                        .s
                        .get(self.i)
                        .ok_or_else(|| self.err("unterminated string"))?;
                    self.i += 1;
                    match e {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{8}'),
                        b'f' => out.push('\u{c}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hi = self.hex4()?;
                            let cp = if (0xD800..0xDC00).contains(&hi) {
                                if !self.s[self.i..].starts_with(b"\\u") {
                                    return Err(self.err("lone surrogate"));
                                }
                                self.i += 2;
                                let lo = self.hex4()?;
                                if !(0xDC00..0xE000).contains(&lo) {
                                    return Err(self.err("lone surrogate"));
                                }
                                0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00)
                            } else {
                                hi
                            };
                            out.push(char::from_u32(cp).ok_or_else(|| self.err("lone surrogate"))?);
                        }
                        _ => return Err(self.err("unknown escape")),
                    }
                }
                Some(_) => return Err(self.err("control character in string")),
            }
        }
    }

    fn digits(&mut self) -> usize {
        let start = self.i;
        while matches!(self.s.get(self.i), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        self.i - start
    }

    fn number(&mut self) -> Result<Json, JsonError> {
        let start = self.i;
        if self.s.get(self.i) == Some(&b'-') {
            self.i += 1;
        }
        match self.s.get(self.i) {
            Some(b'0') => self.i += 1,
            Some(b'1'..=b'9') => {
                self.digits();
            }
            _ => return Err(self.err("digit expected")),
        }
        if self.s.get(self.i) == Some(&b'.') {
            self.i += 1;
            if self.digits() == 0 {
                return Err(self.err("digit expected after `.`"));
            }
        }
        if matches!(self.s.get(self.i), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.s.get(self.i), Some(b'+' | b'-')) {
                self.i += 1;
            }
            if self.digits() == 0 {
                return Err(self.err("digit expected in exponent"));
            }
        }
        // ⚠️ `f64::from_str` は桁あふれを ±∞ にする (JSON の数は double として読む)
        let text =
            std::str::from_utf8(&self.s[start..self.i]).map_err(|_| self.err("bad number"))?;
        text.parse::<f64>()
            .map(Json::Number)
            .map_err(|_| self.err("bad number"))
    }
}

/// `x-input` の型
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputType {
    /// 有限な数
    Number,
    /// 有限で整数値の数
    Integer,
    /// 文字列
    Text,
    /// 要素がすべてその型の配列
    List(Box<Self>),
    /// field の組 (欠けてよい field は `optional`)
    Record(Vec<Field>),
}

/// record の field
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// 名前
    pub name: String,
    /// 欠けてよいか
    pub optional: bool,
    /// 型
    pub ty: InputType,
}

/// 型の text を読めなかった理由
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeError(pub String);

impl fmt::Display for TypeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "x-input type: {}", self.0)
    }
}

impl std::error::Error for TypeError {}

impl InputType {
    /// 型の text を読む (module doc の文法)
    ///
    /// # Errors
    ///
    /// 文法に合わない時、record の field 名が重なる時
    pub fn parse(text: &str) -> Result<Self, TypeError> {
        let (t, rest) = Self::parse_prefix(text.trim())?;
        if rest.trim().is_empty() {
            Ok(t)
        } else {
            Err(TypeError(format!("text after the type: `{}`", rest.trim())))
        }
    }

    fn parse_prefix(s: &str) -> Result<(Self, &str), TypeError> {
        let s = s.trim_start();
        for (word, t) in [
            ("number", Self::Number),
            ("integer", Self::Integer),
            ("text", Self::Text),
        ] {
            if let Some(rest) = s.strip_prefix(word) {
                if !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
                    return Ok((t, rest));
                }
            }
        }
        if let Some(rest) = s.strip_prefix("list of ") {
            let (inner, rest) = Self::parse_prefix(rest)?;
            return Ok((Self::List(Box::new(inner)), rest));
        }
        if let Some(mut rest) = s.strip_prefix("record(") {
            let mut fields: Vec<Field> = Vec::new();
            loop {
                let (name, after) = rest
                    .split_once(':')
                    .ok_or_else(|| TypeError(format!("field name expected at `{rest}`")))?;
                let name = name.trim();
                let ok_name = !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
                    && !name.starts_with(|c: char| c.is_ascii_digit());
                if !ok_name {
                    return Err(TypeError(format!("bad field name `{name}`")));
                }
                if fields.iter().any(|f| f.name == name) {
                    return Err(TypeError(format!("field `{name}` appears twice")));
                }
                let after = after.trim_start();
                let (optional, after) = after
                    .strip_prefix("optional ")
                    .map_or((false, after), |r| (true, r));
                let (ty, after) = Self::parse_prefix(after)?;
                fields.push(Field {
                    name: name.to_owned(),
                    optional,
                    ty,
                });
                let after = after.trim_start();
                if let Some(r) = after.strip_prefix(',') {
                    rest = r;
                } else if let Some(r) = after.strip_prefix(')') {
                    return Ok((Self::Record(fields), r));
                } else {
                    return Err(TypeError(format!("`,` or `)` expected at `{after}`")));
                }
            }
        }
        Err(TypeError(format!("type expected at `{s}`")))
    }

    /// 正規形の text (空白を詰めた書き方) law の識別子はこの text を hash する
    #[must_use]
    pub fn canonical(&self) -> String {
        match self {
            Self::Number => "number".to_owned(),
            Self::Integer => "integer".to_owned(),
            Self::Text => "text".to_owned(),
            Self::List(t) => format!("list of {}", t.canonical()),
            Self::Record(fs) => {
                let parts: Vec<String> = fs
                    .iter()
                    .map(|f| {
                        format!(
                            "{}: {}{}",
                            f.name,
                            if f.optional { "optional " } else { "" },
                            f.ty.canonical()
                        )
                    })
                    .collect();
                format!("record({})", parts.join(", "))
            }
        }
    }

    /// 値が型に合うか ⚠️ 合わない部分が 1 つでもあれば全体が合わない
    #[must_use]
    pub fn matches(&self, v: &Json) -> bool {
        match (self, v) {
            (Self::Number, Json::Number(x)) => x.is_finite(),
            (Self::Integer, Json::Number(x)) => x.is_finite() && x.fract() == 0.0,
            (Self::Text, Json::Text(_)) => true,
            (Self::List(t), Json::Array(xs)) => xs.iter().all(|x| t.matches(x)),
            (Self::Record(fs), Json::Object(_)) => fs
                .iter()
                .all(|f| v.get(&f.name).map_or(f.optional, |x| f.ty.matches(x))),
            _ => false,
        }
    }
}

/// law の種類 (型に合わない入力の扱いが違う)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LawKind {
    /// 監査: 合わない入力は測られていない
    Audit,
    /// 量の法則: 合わない入力は拒否
    Quantitative,
}

/// 1 つの `x-input` を読んだ結果
#[derive(Debug, Clone, PartialEq)]
pub enum Read<'a> {
    /// 型に合った値
    Value(&'a Json),
    /// 測られていない (欠けている、または監査で型に合わない)
    NotMeasured,
    /// 拒否 (量の法則で型に合わない)
    Rejected(String),
}

/// `x-input` を 1 つ読む 欠けている入力は [`Read::NotMeasured`] (量の法則で欠けた入力を
/// request の誤りとするのは呼び出し側)
#[must_use]
pub fn read<'a>(name: &str, ty: &InputType, value: Option<&'a Json>, kind: LawKind) -> Read<'a> {
    match value {
        None => Read::NotMeasured,
        Some(v) if ty.matches(v) => Read::Value(v),
        Some(_) => match kind {
            LawKind::Audit => Read::NotMeasured,
            LawKind::Quantitative => {
                Read::Rejected(format!("`{name}` does not match `{}`", ty.canonical()))
            }
        },
    }
}

/// 監査の量の導出 (`x-metric <名前> = <式>`)
///
/// ```text
/// metric := count(<input>) | distinct(<input>[].<field>) | distinct(set(<input>[].<field>))
/// ```
///
/// - `count` は list の入力の要素の数
/// - `distinct` は要素の field の値の異なるものの数 (値は型も含めて比べる: text の `"1"` と数の `1` は別)
/// - `set(...)` は各要素の field (list) を順序と重複を無視した集合として読む
/// - `optional` な field が 1 つの要素でも欠けていれば、その量は測られていない
/// - 入力が測られていなければ (欠けている / 型に合わない)、その入力から導く量はすべて測られていない
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetricExpr {
    /// `count(<input>)`
    Count {
        /// 入力の名前
        input: String,
    },
    /// `count(<input> where <cond> and ...)`: the elements for which every condition holds
    CountWhere {
        /// the input (a list of records)
        input: String,
        /// the conditions, in the order written
        conds: Vec<Cond>,
    },
    /// `distinct(<input>[].<field>)` (`set` なら field の list を集合として読む)
    Distinct {
        /// 入力の名前
        input: String,
        /// 要素の field
        field: String,
        /// field の list を集合として読むか
        as_set: bool,
    },
}

/// One condition of a filtered count (`<field> == <literal>`, `!=`, `absent`, `present`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cond {
    /// the field of the record
    pub field: String,
    /// what is tested
    pub test: CondTest,
}

/// What a condition of a filtered count tests
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CondTest {
    /// `== <literal>`
    Eq(CondLiteral),
    /// `!= <literal>`
    Ne(CondLiteral),
    /// `absent`
    Absent,
    /// `present`
    Present,
}

/// A literal of a filtered count: a text (no escapes) or an integer (0 ..= 2^53 - 1)
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CondLiteral {
    /// `"..."`
    Text(String),
    /// ASCII digits
    Integer(u64),
}

impl CondLiteral {
    fn parse(w: &str) -> Result<Self, TypeError> {
        if let Some(inner) = w.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
            if inner.contains('\\') || inner.contains('"') {
                return Err(TypeError(format!("a text literal has no escapes: `{w}`")));
            }
            return Ok(Self::Text(inner.to_owned()));
        }
        let digits = !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
        match w.parse::<u64>() {
            Ok(n) if digits && (w == "0" || !w.starts_with('0')) && n < (1 << 53) => {
                Ok(Self::Integer(n))
            }
            _ => Err(TypeError(format!("not a literal: `{w}`"))),
        }
    }

    fn canonical(&self) -> String {
        match self {
            Self::Text(s) => format!("\"{s}\""),
            Self::Integer(n) => n.to_string(),
        }
    }

    /// the value of a field (already of its declared type) equals the literal
    fn equals(&self, v: &Json) -> bool {
        match (self, v) {
            (Self::Text(s), Json::Text(t)) => s == t,
            #[allow(
                clippy::cast_precision_loss,
                reason = "the literal is at most 2^53 - 1, exact in f64"
            )]
            (Self::Integer(n), Json::Number(x)) => {
                x.partial_cmp(&(*n as f64)) == Some(std::cmp::Ordering::Equal)
            }
            _ => false,
        }
    }
}

/// The words of a filtered count: separated by spaces or tabs; a text literal is one word
/// (its spaces belong to it) and stands alone
fn filter_words(inner: &str) -> Result<Vec<&str>, TypeError> {
    let b = inner.as_bytes();
    let mut words = Vec::new();
    let mut k = 0;
    while k < b.len() {
        if b[k] == b' ' || b[k] == b'\t' {
            k += 1;
            continue;
        }
        let start = k;
        if b[k] == b'"' {
            let end = inner[k + 1..]
                .find('"')
                .ok_or_else(|| TypeError("an unclosed text literal".to_owned()))?;
            k += end + 2;
        } else {
            while k < b.len() && !matches!(b[k], b' ' | b'\t' | b'"') {
                k += 1;
            }
        }
        words.push(&inner[start..k]);
        if k < b.len() && !matches!(b[k], b' ' | b'\t') {
            return Err(TypeError("a literal is a word of its own".to_owned()));
        }
    }
    Ok(words)
}

/// whether the second word inside `count(` `)` is `where` (decided before any whitespace
/// is removed)
fn second_word_is_where(inner: &str) -> bool {
    let mut it = inner.split([' ', '\t']).filter(|w| !w.is_empty());
    it.next().is_some_and(|w| !w.contains('"')) && it.next() == Some("where")
}

impl MetricExpr {
    /// whether this is a filtered count (`count(<input> where ...)`), decided from the parsed
    /// expression: a name that contains `where` is not one
    #[must_use]
    pub const fn is_filtered(&self) -> bool {
        matches!(self, Self::CountWhere { .. })
    }

    /// a filtered count, or `None` when the text is not one
    fn parse_filtered(text: &str) -> Result<Option<Self>, TypeError> {
        let Some(inner) = text
            .trim()
            .strip_prefix("count(")
            .and_then(|r| r.strip_suffix(')'))
        else {
            return Ok(None);
        };
        if !second_word_is_where(inner) {
            return Ok(None);
        }
        // inside a filtered count only spaces and tabs separate words: any other white space
        // (NBSP, U+3000, U+001C-001F, ...) is a law error, also inside a text literal
        if inner.chars().any(|c| {
            c != ' ' && c != '\t' && (c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
        }) {
            return Err(TypeError(
                "filtered count: white space other than a space or a tab".to_owned(),
            ));
        }
        let words = filter_words(inner)?;
        let input = words[0];
        if !input
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return Err(TypeError(format!("filtered count: input `{input}`")));
        }
        let mut conds = Vec::new();
        for group in words[2..].split(|w| *w == "and") {
            let what = match group {
                [_, "absent"] => CondTest::Absent,
                [_, "present"] => CondTest::Present,
                [_, "==", lit] => CondTest::Eq(CondLiteral::parse(lit)?),
                [_, "!=", lit] => CondTest::Ne(CondLiteral::parse(lit)?),
                _ => {
                    return Err(TypeError(format!(
                        "filtered count: not a condition: `{}`",
                        group.join(" ")
                    )))
                }
            };
            conds.push(Cond {
                field: group[0].to_owned(),
                test: what,
            });
        }
        Ok(Some(Self::CountWhere {
            input: input.to_owned(),
            conds,
        }))
    }

    /// The law-file rules of a filtered count, decided from the file alone: the input is a
    /// declared list of records, each field is one of its fields, `absent` / `present` name an
    /// optional field, `==` / `!=` compare a text field with a text literal or an integer field
    /// with an integer literal, and on an optional field only after `<field> present`
    ///
    /// # Errors
    ///
    /// The first rule the expression breaks
    pub fn check(&self, inputs: &[(String, InputType)]) -> Result<(), TypeError> {
        let Self::CountWhere { input, conds } = self else {
            return Ok(());
        };
        let fields = match inputs.iter().find(|(n, _)| n == input).map(|(_, t)| t) {
            Some(InputType::List(inner)) => match inner.as_ref() {
                InputType::Record(fields) => fields,
                _ => {
                    return Err(TypeError(format!(
                        "filtered count: `{input}` is not a list of records"
                    )))
                }
            },
            _ => {
                return Err(TypeError(format!(
                    "filtered count: `{input}` is not declared as a list of records"
                )))
            }
        };
        let mut present: Vec<&str> = Vec::new();
        for c in conds {
            let f = fields.iter().find(|f| f.name == c.field).ok_or_else(|| {
                TypeError(format!(
                    "filtered count: the record has no field `{}`",
                    c.field
                ))
            })?;
            match &c.test {
                CondTest::Absent | CondTest::Present if !f.optional => {
                    return Err(TypeError(format!(
                        "filtered count: `{}` is not optional",
                        c.field
                    )))
                }
                CondTest::Present => present.push(&c.field),
                CondTest::Absent => {}
                CondTest::Eq(lit) | CondTest::Ne(lit) => {
                    if f.optional && !present.contains(&c.field.as_str()) {
                        return Err(TypeError(format!(
                            "filtered count: `{}` needs `{} present` before it",
                            c.field, c.field
                        )));
                    }
                    let fits = matches!(
                        (&f.ty, lit),
                        (InputType::Text, CondLiteral::Text(_))
                            | (InputType::Integer, CondLiteral::Integer(_))
                    );
                    if !fits {
                        return Err(TypeError(format!(
                            "filtered count: `{}` compares a {:?} field with {}",
                            c.field,
                            f.ty,
                            lit.canonical()
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// 式を読む
    ///
    /// # Errors
    ///
    /// 文法に合わない時
    pub fn parse(text: &str) -> Result<Self, TypeError> {
        if let Some(e) = Self::parse_filtered(text)? {
            return Ok(e);
        }
        let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let bad = || TypeError(format!("metric expression expected, got `{}`", text.trim()));
        let name_ok = |n: &str| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
                && !n.starts_with(|c: char| c.is_ascii_digit())
        };
        let path = |p: &str| -> Option<(String, String)> {
            let (input, field) = p.split_once("[].")?;
            (name_ok(input) && name_ok(field)).then(|| (input.to_owned(), field.to_owned()))
        };
        if let Some(inner) = t.strip_prefix("count(").and_then(|r| r.strip_suffix(')')) {
            return if name_ok(inner) {
                Ok(Self::Count {
                    input: inner.to_owned(),
                })
            } else {
                Err(bad())
            };
        }
        let inner = t
            .strip_prefix("distinct(")
            .and_then(|r| r.strip_suffix(')'))
            .ok_or_else(bad)?;
        let (inner, as_set) = inner
            .strip_prefix("set(")
            .and_then(|r| r.strip_suffix(')'))
            .map_or((inner, false), |r| (r, true));
        let (input, field) = path(inner).ok_or_else(bad)?;
        Ok(Self::Distinct {
            input,
            field,
            as_set,
        })
    }

    /// 正規形の text (識別子はこの text を hash する)
    #[must_use]
    pub fn canonical(&self) -> String {
        match self {
            Self::Count { input } => format!("count({input})"),
            Self::CountWhere { input, conds } => {
                let conds: Vec<String> = conds
                    .iter()
                    .map(|c| match &c.test {
                        CondTest::Eq(l) => format!("{} == {}", c.field, l.canonical()),
                        CondTest::Ne(l) => format!("{} != {}", c.field, l.canonical()),
                        CondTest::Absent => format!("{} absent", c.field),
                        CondTest::Present => format!("{} present", c.field),
                    })
                    .collect();
                format!("count({input} where {})", conds.join(" and "))
            }
            Self::Distinct {
                input,
                field,
                as_set: false,
            } => format!("distinct({input}[].{field})"),
            Self::Distinct {
                input,
                field,
                as_set: true,
            } => format!("distinct(set({input}[].{field}))"),
        }
    }

    /// 入力の名前
    #[must_use]
    pub fn input(&self) -> &str {
        match self {
            Self::Count { input }
            | Self::CountWhere { input, .. }
            | Self::Distinct { input, .. } => input,
        }
    }

    /// 量を導く `value` は型に合った入力 (測られていなければ `None`) 測られていない量は `None`
    #[must_use]
    pub fn evaluate(&self, value: Option<&Json>) -> Option<f64> {
        let Some(Json::Array(items)) = value else {
            return None;
        };
        #[allow(clippy::cast_precision_loss, reason = "counts are small")]
        let count = |n: usize| n as f64;
        match self {
            Self::Count { .. } => Some(count(items.len())),
            Self::CountWhere { conds, .. } => Some(count(
                items
                    .iter()
                    .filter(|it| {
                        conds.iter().all(|c| match &c.test {
                            CondTest::Absent => it.get(&c.field).is_none(),
                            CondTest::Present => it.get(&c.field).is_some(),
                            CondTest::Eq(l) => it.get(&c.field).is_some_and(|v| l.equals(v)),
                            CondTest::Ne(l) => it.get(&c.field).is_some_and(|v| !l.equals(v)),
                        })
                    })
                    .count(),
            )),
            Self::Distinct { field, as_set, .. } => {
                let mut seen: Vec<Vec<u8>> = Vec::new();
                for it in items {
                    // optional field が欠けた要素が 1 つでもあれば測られていない
                    let v = it.get(field)?;
                    let key = if *as_set {
                        let Json::Array(xs) = v else { return None };
                        let mut ks: Vec<Vec<u8>> = xs.iter().map(value_key).collect();
                        ks.sort();
                        ks.dedup();
                        ks.concat_with_len()
                    } else {
                        value_key(v)
                    };
                    if !seen.contains(&key) {
                        seen.push(key);
                    }
                }
                Some(count(seen.len()))
            }
        }
    }
}

/// A quantity derived from a series of samples (law file `x-series <name> = <expression>`)
///
/// ```text
/// series := flashes_above(<input>, <window>, <delta>, <darker_below>, <limit>)
/// ```
///
/// `flashes_above` reads a list of numbers (a luminance series sampled at a fixed rate, the
/// rate chosen by whoever measures it) and gives how many flashes the busiest stretch of
/// `window` consecutive samples has above `limit` (0 when none has more):
///
/// - the samples are reduced to their extremes with a hysteresis of `delta`: the direction
///   turns only when the series has moved at least `delta` back from the running extreme, so
///   a smaller reversal inside a rise or a fall does not split it (consecutive extremes then
///   alternate in direction and differ by at least `delta`)
/// - a transition is a change between consecutive extremes whose darker end is below
///   `darker_below`; it happens at the later extreme
/// - a flash is a pair of opposing changes (WCAG 2.3.1); the transitions alternate in
///   direction, so the flashes of a stretch are half its transitions, rounded down; with fewer
///   than `window` samples the whole list is the one stretch
///
/// The value is therefore `max(0, max_flashes - limit)`, so a law states a limit as
/// `expect <name> == 0`. A list with a sample that is not a finite number is not measured.
/// [`AUDIT_SERIES_SEMANTICS_ID`] pins this behaviour and is in the identifier of every audit
/// law that declares a series (and of no other).
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesExpr {
    /// the input the samples come from (a `list number`)
    pub input: String,
    /// samples per stretch, at least 2
    pub window: u32,
    /// the smallest step that is a transition, in `(0, 1]`
    pub delta: f64,
    /// a step is a transition only when its darker end is below this, in `(0, 1]`
    pub darker_below: f64,
    /// how many flashes a stretch may have
    pub limit: u32,
}

/// The most samples a series is read with
pub const MAX_SERIES_SAMPLES: usize = 1 << 20;

impl SeriesExpr {
    /// Reads a series expression
    ///
    /// # Errors
    ///
    /// When it is not `flashes_above(<input>, <window>, <delta>, <darker_below>, <limit>)`
    /// with an input name, a window of at least 2, `delta` and `darker_below` in `(0, 1]` and
    /// a whole-number limit
    pub fn parse(text: &str) -> Result<Self, TypeError> {
        let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        let bad = || {
            TypeError(format!(
                "series expression `flashes_above(<input>, <window>, <delta>, <darker_below>, <limit>)` expected, got `{}`",
                text.trim()
            ))
        };
        let inner = compact
            .strip_prefix("flashes_above(")
            .and_then(|r| r.strip_suffix(')'))
            .ok_or_else(bad)?;
        let parts: Vec<&str> = inner.split(',').collect();
        let [input, window, delta, below, limit] = parts[..] else {
            return Err(bad());
        };
        let name_ok = !input.is_empty()
            && input
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
            && !input.starts_with(|c: char| c.is_ascii_digit());
        let whole = |s: &str| -> Option<u32> {
            (s.bytes().all(|b| b.is_ascii_digit())
                && !s.is_empty()
                && (s == "0" || !s.starts_with('0')))
            .then(|| s.parse().ok())
            .flatten()
        };
        let unit = |s: &str| -> Option<f64> {
            crate::runtime_parser::law_number(s).filter(|v| *v > 0.0 && *v <= 1.0)
        };
        match (
            name_ok,
            whole(window),
            unit(delta),
            unit(below),
            whole(limit),
        ) {
            (true, Some(samples), Some(step), Some(darker), Some(most)) if samples >= 2 => {
                Ok(Self {
                    input: input.to_owned(),
                    window: samples,
                    delta: step,
                    darker_below: darker,
                    limit: most,
                })
            }
            _ => Err(bad()),
        }
    }

    /// The canonical text (the identifier hashes it): numbers in their shortest round-trip form
    #[must_use]
    pub fn canonical(&self) -> String {
        format!(
            "flashes_above({},{},{:?},{:?},{})",
            self.input, self.window, self.delta, self.darker_below, self.limit
        )
    }

    /// The value for the input `value` (`None` when it is not measured: missing, not a list,
    /// a sample that is not a finite number, or more than [`MAX_SERIES_SAMPLES`] samples)
    #[must_use]
    pub fn evaluate(&self, value: Option<&Json>) -> Option<f64> {
        let Some(Json::Array(items)) = value else {
            return None;
        };
        if items.len() > MAX_SERIES_SAMPLES {
            return None;
        }
        let samples: Vec<f64> = items
            .iter()
            .map(|v| match v {
                Json::Number(x) if x.is_finite() => Some(*x),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let most = max_flashes(&samples, self.window, self.delta, self.darker_below);
        Some(f64::from(most.saturating_sub(self.limit)))
    }
}

/// The most flashes any stretch of `window` consecutive samples has (see [`SeriesExpr`])
#[must_use]
pub fn max_flashes(samples: &[f64], window: u32, delta: f64, darker_below: f64) -> u32 {
    // the transitions alternate in direction, so `k` of them hold `k / 2` opposing pairs: the
    // changes between extremes alternate, and a change left out (both ends at or above
    // darker_below) is followed by a rise that is left out too (it starts at or above it) and
    // preceded by a change that ends at or above it, so the ones kept still alternate
    let at = flash_transitions(samples, delta, darker_below);
    let window = usize::try_from(window).unwrap_or(usize::MAX);
    if samples.len() <= window {
        return u32::try_from(at.len() / 2).unwrap_or(u32::MAX);
    }
    // the stretch [start, start + window): the transitions whose index is inside it
    let mut most = 0;
    let (mut lo, mut hi) = (0, 0);
    for start in 0..=samples.len() - window {
        while lo < at.len() && at[lo] < start {
            lo += 1;
        }
        while hi < at.len() && at[hi] < start + window {
            hi += 1;
        }
        most = most.max(hi - lo);
    }
    u32::try_from(most / 2).unwrap_or(u32::MAX)
}

/// A sample of a series: (index, value)
type Extreme = (usize, f64);

/// The transitions of `samples` (see [`SeriesExpr`]): the index of each one's later extreme
fn flash_transitions(samples: &[f64], delta: f64, darker_below: f64) -> Vec<usize> {
    let Some(&first) = samples.first() else {
        return Vec::new();
    };
    // the extremes with a hysteresis of `delta`: before a direction is known, the lowest and
    // highest samples so far; then the extreme the leg started from and its running extreme
    let (mut low, mut high) = ((0, first), (0, first));
    let mut leg: Option<(Extreme, Extreme, bool)> = None;
    let mut legs: Vec<(Extreme, Extreme)> = Vec::new();
    for (i, &v) in samples.iter().enumerate().skip(1) {
        match leg {
            None => {
                if v < low.1 {
                    low = (i, v);
                }
                if v > high.1 {
                    high = (i, v);
                }
                if high.1 - low.1 >= delta {
                    leg = Some(if high.0 > low.0 {
                        (low, high, true)
                    } else {
                        (high, low, false)
                    });
                }
            }
            Some((from, to, up)) => {
                if (up && v > to.1) || (!up && v < to.1) {
                    leg = Some((from, (i, v), up));
                } else if (to.1 - v).abs() >= delta {
                    legs.push((from, to));
                    leg = Some((to, (i, v), !up));
                }
            }
        }
    }
    if let Some((from, to, _)) = leg {
        legs.push((from, to));
    }
    legs.into_iter()
        .filter(|(a, b)| crate::det_math::min64(a.1, b.1) < darker_below)
        .map(|(_, b)| b.0)
        .collect()
}

/// What a series quantity means, as pins measured from [`max_flashes`] and
/// [`SeriesExpr::evaluate`] ([`audit_series_fingerprints`]; the oracle recomputes every one)
pub const AUDIT_SERIES_SEMANTICS_PINS: &[(&str, [u8; 32])] = &[(
    "audit series: extremes with a hysteresis of delta, transitions below darker_below, flashes as opposing pairs per window",
    crate::law_id::hex32("456c81297b8e28b243aecffb6283af3decda219c4cee18fa8962ceda94e3f125"),
)];

/// The fold of [`AUDIT_SERIES_SEMANTICS_PINS`], in the identifier of every audit law that
/// declares an `x-series` (and of no other, so the identifiers of existing laws do not move)
pub const AUDIT_SERIES_SEMANTICS_ID: [u8; 32] =
    crate::law_id::hex32("778b519f113313cfdba2cc938c68611949c07658372e41b29956874b4db06b1b");

/// The measured value of every pin of [`AUDIT_SERIES_SEMANTICS_PINS`]
///
/// # Panics
///
/// If the probe expression does not parse (the oracle parses it first)
#[must_use]
pub fn audit_series_fingerprints() -> Vec<(&'static str, [u8; 32])> {
    let mut h = Sha256::new();
    let square = |period: usize, n: usize, hi: f64, lo: f64| -> Vec<f64> {
        (0..n)
            .map(|i| {
                if (i / period).is_multiple_of(2) {
                    hi
                } else {
                    lo
                }
            })
            .collect()
    };
    let cases: Vec<(Vec<f64>, u32, f64, f64)> = vec![
        (square(5, 120, 1.0, 0.0), 60, 0.1, 0.8),
        (square(10, 120, 1.0, 0.0), 60, 0.1, 0.8),
        (square(5, 120, 0.95, 0.85), 60, 0.1, 0.8),
        (square(5, 120, 0.3, 0.2), 60, 0.1, 0.8),
        (square(5, 120, 0.3, 0.19), 60, 0.1, 0.8),
        (
            (0..120).map(|i| f64::from(i) / 119.0).collect(),
            60,
            0.1,
            0.8,
        ),
        (vec![0.0, 1.0, 1.0, 0.5, 0.0, 0.0, 1.0], 60, 0.1, 0.8),
        (vec![0.0, 0.5, 1.0, 0.5, 0.0], 3, 0.1, 0.8),
        (vec![0.0, 0.5, 0.45, 0.95], 60, 0.1, 0.8),
        (
            vec![0.0, 0.5, 0.45, 0.95, 0.0, 0.5, 0.45, 0.95, 0.0],
            60,
            0.1,
            0.8,
        ),
        (vec![0.0, 0.9, 0.85, 0.0, 0.9, 0.85], 60, 0.1, 0.8),
        (vec![], 60, 0.1, 0.8),
        (vec![0.5], 2, 0.1, 0.8),
    ];
    for (s, w, d, b) in &cases {
        h.update(max_flashes(s, *w, *d, *b).to_le_bytes());
    }
    let e = SeriesExpr::parse("flashes_above(l, 60, 0.1, 0.8, 3)").expect("the probe parses");
    for v in [
        Json::Array(
            square(5, 120, 1.0, 0.0)
                .into_iter()
                .map(Json::Number)
                .collect(),
        ),
        Json::Array(vec![Json::Number(0.0), Json::Number(f64::NAN)]),
        Json::Array(vec![Json::Number(0.0), Json::Text("1".into())]),
        Json::Number(1.0),
    ] {
        match e.evaluate(Some(&v)) {
            Some(x) => {
                h.update([1]);
                h.update(x.to_bits().to_le_bytes());
            }
            None => h.update([0]),
        }
    }
    h.update(e.canonical().as_bytes());
    vec![(AUDIT_SERIES_SEMANTICS_PINS[0].0, h.finalize().into())]
}

/// The law of the filtered-count probe (conformance/TASK.md "Filtered count", first block;
/// a test checks the two are the same text)
pub const AUDIT_WHERE_PROBE_LAW: &str = r#"law where_semantics
kind audit
x-input b list of record(kind: text, tag: optional text, n: integer)
x-metric own = count(b where kind == "own")
x-metric other = count(b where kind != "own")
x-metric untagged = count(b where tag absent)
x-metric tagged = count(b where tag present)
x-metric tag_a = count(b where tag present and tag == "a")
x-metric own_untagged = count(b where kind == "own" and tag absent)
x-metric threes = count(b where n == 3)
begin audit
audit where-semantics
expect own == 2
expect other == 1
expect untagged == 1
expect tagged == 2
expect tag_a == 1
expect own_untagged == 1
expect threes == 2
end audit
"#;

/// The requests of the filtered-count probe (TASK.md, second block, one per line)
pub const AUDIT_WHERE_PROBE_REQUESTS: &[&str] = &[
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "n": 3.0}, {"kind": "Own", "tag": "b", "n": 4}]}"#,
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "n": 3.0}, {"kind": "own", "tag": "b", "n": 4}]}"#,
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "tag": "c", "n": 3}, {"kind": "Own", "tag": "b", "n": 4}]}"#,
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "n": 3}, {"kind": "Own", "tag": "a", "n": 4}]}"#,
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "n": 3}, {"kind": "Own", "tag": "b", "n": 3}]}"#,
    r#"{"b": [{"kind": "own", "tag": "a", "n": 3}, {"kind": "own", "n": 3}, {"tag": "b", "n": 4}]}"#,
    r#"{"b": []}"#,
    "{}",
];

/// The `x-metric` lines of the filtered-count probe, each added to the law before
/// `begin audit` (TASK.md, third block): whether the law then reads
pub const AUDIT_WHERE_PROBE_LINES: &[&str] = &[
    r#"x-metric e1 = count(b where tag present and tag != "a")"#,
    r#"x-metric e2 = count(b where tag == "a")"#,
    r#"x-metric e3 = count(b where tag != "a")"#,
    "x-metric e4 = count(b where kind == 3)",
    r#"x-metric e5 = count(b where n == "3")"#,
    "x-metric e6 = count(b where kind absent)",
    "x-metric e7 = count(b where n present)",
    r#"x-metric e8 = count(b where tag present and tag == "a" and n != 4)"#,
];

/// What a filtered count means, as a pin measured by [`audit_where_fingerprints`] (the oracle
/// recomputes it, and `conformance/where_semantics.py` computes it with the reference reader)
///
/// `in` (a later form of a condition) gets its own pin, folded only into laws that use it, so
/// a law that uses `where` alone keeps its identifier when `in` is added
pub const AUDIT_WHERE_SEMANTICS_PINS: &[(&str, [u8; 32])] = &[(
    "audit filtered count",
    crate::law_id::hex32("814e24616c65028850e3c9e481c21e08ea8b259375e96f24461c01789251a890"),
)];

/// The fold of [`AUDIT_WHERE_SEMANTICS_PINS`]
///
/// It is in the identifier of every audit law one of whose `x-metric` lines is a filtered count
/// (and of no other, so the identifiers of other laws do not move), after the series semantics
/// when a law has both
pub const AUDIT_WHERE_SEMANTICS_ID: [u8; 32] =
    crate::law_id::hex32("3f215dd4b09c78bd88cce6c47f552992988018382d7ed4c12556d222ded3e947");

/// The answer of an audit law as one line (TASK.md "Filtered count")
fn answer_line(v: &crate::audit_law::Verdict) -> String {
    use crate::audit_law::Verdict;
    let (word, subject) = match v {
        Verdict::Supports => ("supports", None),
        Verdict::NoEvidence { metric } => ("no_evidence", Some(metric.clone())),
        Verdict::Breaks { metric, .. } => ("breaks", Some(metric.clone())),
        Verdict::OutOfRange { key } => ("out_of_range", Some(key.clone())),
        Verdict::ParameterUpdate { key, .. } => ("parameter_update", Some(key.clone())),
        Verdict::Undecided { reason } => ("undecided", reason.split('`').nth(1).map(str::to_owned)),
    };
    let subject = subject.map_or_else(
        || "null".to_owned(),
        |s| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"")),
    );
    format!("{{\"outputs\": {{\"verdict\": \"{word}\", \"subject\": {subject}}}}}")
}

/// The measured value of every pin of [`AUDIT_WHERE_SEMANTICS_PINS`]
///
/// If the probe law or a probe request does not read, the measured text is that error instead,
/// so the value cannot equal the recorded pin
#[must_use]
pub fn audit_where_fingerprints() -> Vec<(&'static str, [u8; 32])> {
    let text = audit_where_measured_text().unwrap_or_else(|e| e);
    let mut h = Sha256::new();
    h.update(text.as_bytes());
    vec![(AUDIT_WHERE_SEMANTICS_PINS[0].0, h.finalize().into())]
}

/// the measured text of the pin: each request and its answer line, then each extra line and
/// whether the law file still reads (an error text when the probe itself does not read)
fn audit_where_measured_text() -> Result<String, String> {
    use std::fmt::Write as _;
    let law = audit_law_from_file(AUDIT_WHERE_PROBE_LAW)
        .map_err(|e| format!("the probe law does not read: {e:?}"))?;
    let mut text = String::new();
    for r in AUDIT_WHERE_PROBE_REQUESTS {
        let req =
            parse_json(r).map_err(|e| format!("a probe request does not read: {r}: {e:?}"))?;
        let v = law.evaluate(&measurements(&law, &req));
        let _ = writeln!(text, "{r} -> {}", answer_line(&v));
    }
    for line in AUDIT_WHERE_PROBE_LINES {
        let with =
            AUDIT_WHERE_PROBE_LAW.replacen("begin audit\n", &format!("{line}\nbegin audit\n"), 1);
        let reads = if audit_law_from_file(&with).is_ok() {
            "reads"
        } else {
            "law error"
        };
        let _ = writeln!(text, "{line} -> {reads}");
    }
    Ok(text)
}

/// 値を比べるための key (型の tag と中身、数は `+0.0` を足した bit = 0 の符号を読まない)
///
/// 型の tag は今の型の文法では区別に効かない (union 型が無く、1 つの field の値はすべて同じ型)
/// ので、tag を外す変異は試験で red にならない 型の文法に union を足す時に効く
fn value_key(v: &Json) -> Vec<u8> {
    let mut out = Vec::new();
    match v {
        Json::Null => out.push(0),
        Json::Bool(b) => out.extend([1, u8::from(*b)]),
        Json::Number(x) => {
            out.push(2);
            out.extend((x + 0.0).to_bits().to_le_bytes());
        }
        Json::Text(t) => {
            out.push(3);
            out.extend(t.as_bytes());
        }
        Json::Array(xs) => {
            out.push(4);
            out.extend(
                xs.iter()
                    .map(value_key)
                    .collect::<Vec<_>>()
                    .concat_with_len(),
            );
        }
        Json::Object(kv) => {
            out.push(5);
            for (k, x) in kv {
                out.extend((k.len() as u64).to_le_bytes());
                out.extend(k.as_bytes());
                out.extend(value_key(x));
            }
        }
    }
    out
}

/// key の列を 1 つの key に (各 key に長さを付けて連結、境界が曖昧にならない)
trait ConcatWithLen {
    fn concat_with_len(&self) -> Vec<u8>;
}

impl ConcatWithLen for Vec<Vec<u8>> {
    fn concat_with_len(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for k in self {
            out.extend((k.len() as u64).to_le_bytes());
            out.extend(k);
        }
        out
    }
}

/// request の `inputs` (object、`{}` も可) から監査の実測を作る (law file の宣言に従う)
///
/// - `x-input` の型に合う値だけが測られる (合わない入力は測られていない、[`read`])
/// - 型を持たない入力: 有限な数は数として測る (`x-metric` が定める名前は request から読まない)
/// - `range` 項の key の入力 (`list of text`) は成立範囲として測る
/// - `x-metric` の量を導き、`x-at-least <量> <n>` は `n` 未満 (測られていない時も) を 0 にする
#[must_use]
pub fn measurements(
    law: &crate::audit_law::AuditLaw,
    inputs: &Json,
) -> crate::audit_law::Measurements {
    use crate::audit_law::{Clause, Measurements};
    let mut m = Measurements::new();
    let typed = |name: &str| law.inputs().iter().find(|(n, _)| n == name).map(|(_, t)| t);
    let read_typed = |name: &str| -> Option<&Json> {
        let ty = typed(name)?;
        match read(name, ty, inputs.get(name), LawKind::Audit) {
            Read::Value(v) => Some(v),
            _ => None,
        }
    };
    if let Json::Object(kv) = inputs {
        let mut keys: Vec<&str> = kv.iter().map(|(k, _)| k.as_str()).collect();
        keys.sort_unstable();
        keys.dedup();
        for k in keys {
            // a typed input is read through its type, and a name defined by x-metric is
            // never read from the request
            if typed(k).is_some()
                || law.metrics().iter().any(|(n, _)| n == k)
                || law.series().iter().any(|(n, _)| n == k)
            {
                continue;
            }
            if let Some(Json::Number(x)) = inputs.get(k) {
                if x.is_finite() {
                    m = m.with_number(k, *x);
                }
            }
        }
    }
    for c in law.clauses() {
        if let Clause::Range { key, .. } | Clause::Includes { key, .. } = c {
            if let Some(Json::Array(xs)) = read_typed(key) {
                let texts: Vec<&str> = xs
                    .iter()
                    .filter_map(|x| {
                        if let Json::Text(t) = x {
                            Some(t.as_str())
                        } else {
                            None
                        }
                    })
                    .collect();
                m = m.with_range(key, &texts);
            }
        }
    }
    for (name, expr) in law.metrics() {
        if let Some(v) = expr.evaluate(read_typed(expr.input())) {
            m = m.with_number(name, v);
        }
    }
    for (name, expr) in law.series() {
        if let Some(v) = expr.evaluate(read_typed(&expr.input)) {
            m = m.with_number(name, v);
        }
    }
    for (name, n) in law.at_least() {
        if !m.number(name).is_some_and(|v| v >= *n) {
            m = m.with_number(name, 0.0);
        }
    }
    m
}

/// 監査の量の導出の指紋の case: `(law file の text, request の inputs)`
const DERIVATION_CASES: &[(&str, &str)] = &[
    // count / distinct / set、optional の欠け、型違反、空の list
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":["x"],"id":"a"},{"f":["y"],"id":"a"}]}"#,
    ),
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":["x","x"],"id":"a"},{"f":["x"],"id":"b"}]}"#,
    ),
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":["y","x"],"id":"a"},{"f":["x","y"],"id":"a"}]}"#,
    ),
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":["1"],"id":"1"},{"f":["01"],"id":"1.0"}]}"#,
    ),
    (DERIVATION_LAW, r#"{"b":[{"f":[]},{"f":["x"],"id":"a"}]}"#),
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":[],"id":"a"},{"f":[],"id":"a"}]}"#,
    ),
    (DERIVATION_LAW, r#"{"b":[]}"#),
    (DERIVATION_LAW, r#"{"b":[{"f":["x"],"id":5}]}"#),
    (DERIVATION_LAW, r#"{"b":"x"}"#),
    (DERIVATION_LAW, "{}"),
    // a name defined by x-metric is not read from the request
    (
        DERIVATION_LAW,
        r#"{"b":[{"f":["x"],"id":"a"}],"sets":7,"ids":3}"#,
    ),
    (DERIVATION_LAW, r#"{"count":5,"ids":3}"#),
    // plain numbers and ranges
    (DERIVATION_LAW, r#"{"b":[],"n":4,"k":["q","p","q"]}"#),
];

const DERIVATION_LAW: &str = "\
x-input b list of record(f: list of text, id: optional text)
x-input k list of text
x-metric count = count(b)
x-metric sets = distinct(set(b[].f))
x-metric ids = distinct(b[].id)
x-at-least sets 2
begin audit
audit derivation
evidence count
evidence n
range k p q
expect sets == 2
expect ids == 1
end audit
";

/// 監査の量の導出の指紋 — **振る舞いから計算する**
///
/// 固定の law と request を [`audit_law_from_file`] と [`measurements`] で読み、項と
/// 導出が名指しする量の値 (測られたか・bit) を hash する 導出の規則 (count / distinct /
/// 集合 / optional の欠け / 型違反は入力全体 / x-at-least / x-metric の名前は request から
/// 読まない) のどれを変えても値が変わる
///
/// # Panics
///
/// 固定の law と request が読めない時 (定数なので起きない、試験が確かめる)
#[must_use]
pub fn derivation_fingerprint() -> [u8; 32] {
    use crate::audit_law::Clause;
    let mut h = Sha256::new();
    h.update(b"lol.audit-derivation");
    for (law_text, inputs) in DERIVATION_CASES {
        let law = audit_law_from_file(law_text).expect("fingerprint law parses");
        let req = parse_json(inputs).expect("fingerprint inputs parse");
        let m = measurements(&law, &req);
        h.update((inputs.len() as u64).to_le_bytes());
        h.update(inputs.as_bytes());
        let mut names: Vec<&str> = law.metrics().iter().map(|(n, _)| n.as_str()).collect();
        for c in law.clauses() {
            match c {
                Clause::Evidence { metric } | Clause::Expect { metric, .. } => names.push(metric),
                Clause::Range { key, .. } | Clause::Includes { key, .. } => names.push(key),
            }
        }
        // the measured values, by name (the order of the declarations is not a semantics)
        names.sort_unstable();
        names.dedup();
        for name in names {
            h.update((name.len() as u64).to_le_bytes());
            h.update(name.as_bytes());
            match m.number(name) {
                Some(v) => {
                    h.update([1]);
                    h.update(v.to_bits().to_le_bytes());
                }
                None => h.update([0]),
            }
            match m.range(name) {
                Some(r) => {
                    h.update([1]);
                    h.update((r.len() as u64).to_le_bytes());
                    for x in r {
                        h.update((x.len() as u64).to_le_bytes());
                        h.update(x.as_bytes());
                    }
                }
                None => h.update([0]),
            }
        }
    }
    h.finalize().into()
}

/// law file を監査の Law として読めなかった理由
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LawFileError {
    /// `begin audit` ... `end audit` が無い、または閉じていない
    NoAuditBlock,
    /// audit block が読めない
    Audit(String),
    /// 読めない宣言の行: 知らない `x-` 行、keyword の後が空白 1 つ (ASCII space) でない、
    /// 定めていない量への `x-at-least`
    Declaration {
        /// 行 (1 から)
        line: usize,
        /// 理由
        reason: String,
    },
    /// 同じ名前の宣言が 2 度ある (`x-input` / `x-metric`、または同じ量の `x-at-least`)
    Duplicate {
        /// 2 度目の行 (1 から)
        line: usize,
        /// 重なった名前
        name: String,
    },
    /// `x-input` の型が読めない (行番号は 1 から)
    InputType {
        /// 行
        line: usize,
        /// 理由
        error: TypeError,
    },
}

impl fmt::Display for LawFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAuditBlock => {
                write!(f, "law file: no closed `begin audit` ... `end audit` block")
            }
            Self::Audit(e) => write!(f, "law file: audit block: {e}"),
            Self::InputType { line, error } => write!(f, "law file: line {line}: {error}"),
            Self::Declaration { line, reason } => write!(f, "law file: line {line}: {reason}"),
            Self::Duplicate { line, name } => {
                write!(f, "law file: line {line}: `{name}` is declared twice")
            }
        }
    }
}

impl std::error::Error for LawFileError {}

/// The `x-` prefix is reserved: a line whose text (trimmed) starts with `x-` in any case or
/// in a compatibility form (NFKC: full-width `ｘ`, `－`, ...)
/// must be a known declaration, written from the first column, in lowercase, with its
/// keyword followed by exactly one ASCII space; anything else is refused, never skipped
/// (other lines pass) `raw` is the line without its comment, `line` the same trimmed
fn check_declaration(line_no: usize, raw: &str, line: &str) -> Result<(), LawFileError> {
    let mut head = line.chars();
    let reserved = matches!(
        (head.next(), head.next()),
        (Some(a), Some(b)) if X_LIKE.contains(&a) && DASH_LIKE.contains(&b)
    );
    if !reserved {
        return Ok(());
    }
    if !raw.starts_with("x-") {
        return Err(LawFileError::Declaration {
            line: line_no,
            reason: "a line starting with `x-` is a declaration: write it in lowercase from the first column".to_owned(),
        });
    }
    let kw_end = line.find(char::is_whitespace).unwrap_or(line.len());
    let kw = &line[..kw_end];
    if !matches!(kw, "x-input" | "x-metric" | "x-series" | "x-at-least") {
        return Err(LawFileError::Declaration {
            line: line_no,
            reason: format!("unknown declaration `{kw}`"),
        });
    }
    let after = &line[kw_end..];
    if !after.starts_with(' ')
        || after[1..].starts_with(char::is_whitespace)
        || after.trim().is_empty()
    {
        return Err(LawFileError::Declaration {
            line: line_no,
            reason: format!("`{kw}` must be followed by exactly one space"),
        });
    }
    Ok(())
}

/// Format characters (general category Cf, Unicode 16.0) as inclusive ranges: invisible,
/// so a law file must not contain them (they would let readers see different text)
const FORMAT_CHARS: &[(u32, u32)] = &[
    (0x00AD, 0x00AD),
    (0x0600, 0x0605),
    (0x061C, 0x061C),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x0890, 0x0891),
    (0x08E2, 0x08E2),
    (0x180E, 0x180E),
    (0x200B, 0x200F),
    (0x202A, 0x202E),
    (0x2060, 0x2064),
    (0x2066, 0x206F),
    (0xFEFF, 0xFEFF),
    (0xFFF9, 0xFFFB),
    (0x110BD, 0x110BD),
    (0x110CD, 0x110CD),
    (0x13430, 0x1343F),
    (0x1BCA0, 0x1BCA3),
    (0x1D173, 0x1D17A),
    (0xE0001, 0xE0001),
    (0xE0020, 0xE007F),
];

/// Characters whose NFKC form, case-folded, is `x` (Unicode 16.0)
const X_LIKE: &[char] = &[
    '\u{58}',
    '\u{78}',
    '\u{2E3}',
    '\u{2093}',
    '\u{2169}',
    '\u{2179}',
    '\u{24CD}',
    '\u{24E7}',
    '\u{FF38}',
    '\u{FF58}',
    '\u{1CCED}',
    '\u{1D417}',
    '\u{1D431}',
    '\u{1D44B}',
    '\u{1D465}',
    '\u{1D47F}',
    '\u{1D499}',
    '\u{1D4B3}',
    '\u{1D4CD}',
    '\u{1D4E7}',
    '\u{1D501}',
    '\u{1D51B}',
    '\u{1D535}',
    '\u{1D54F}',
    '\u{1D569}',
    '\u{1D583}',
    '\u{1D59D}',
    '\u{1D5B7}',
    '\u{1D5D1}',
    '\u{1D5EB}',
    '\u{1D605}',
    '\u{1D61F}',
    '\u{1D639}',
    '\u{1D653}',
    '\u{1D66D}',
    '\u{1D687}',
    '\u{1D6A1}',
    '\u{1F147}',
];

/// Characters whose NFKC form is `-` (Unicode 16.0)
const DASH_LIKE: &[char] = &['-', '\u{FE63}', '\u{FF0D}'];

/// Whether a character may appear in a law file: TAB and every non-control character,
/// except the format characters and the line / paragraph separators (LF and the CR of a
/// CR LF are taken out before this check)
pub(crate) fn allowed_char(c: char) -> bool {
    let cp = u32::from(c);
    c == '\t'
        || !(c.is_control()
            || c == '\u{2028}'
            || c == '\u{2029}'
            || FORMAT_CHARS.iter().any(|&(lo, hi)| (lo..=hi).contains(&cp)))
}

/// The text of a law file: a line ends with LF, or CR LF (the CR directly before the LF);
/// no other control character (TAB is allowed), no format character (a byte-order mark,
/// a zero-width space, ...) and no line / paragraph separator anywhere
fn check_text(text: &str) -> Result<(), LawFileError> {
    let segments: Vec<&str> = text.split('\n').collect();
    let last = segments.len() - 1;
    for (n, seg) in segments.iter().enumerate() {
        // a CR is a line end only directly before an LF (not at the very end of the text)
        let body = if n < last {
            seg.strip_suffix('\r').unwrap_or(seg)
        } else {
            seg
        };
        if let Some(c) = body.chars().find(|&c| !allowed_char(c)) {
            return Err(LawFileError::Declaration {
                line: n + 1,
                reason: format!(
                    "U+{:04X} is not allowed in a law file (only TAB, LF and the CR of a CR LF among control characters, no format or separator character)",
                    u32::from(c)
                ),
            });
        }
    }
    Ok(())
}

/// `x-metric <name> = <derivation>` (the text after the keyword)
fn metric_line(line: usize, rest: &str) -> Result<(String, MetricExpr), LawFileError> {
    let (name, expr) = rest
        .split_once('=')
        .ok_or_else(|| LawFileError::InputType {
            line,
            error: TypeError("`x-metric <name> = <expression>` expected".to_owned()),
        })?;
    let expr = MetricExpr::parse(expr).map_err(|error| LawFileError::InputType { line, error })?;
    Ok((name.trim().to_owned(), expr))
}

/// A filtered count is checked against the `x-input` types, whatever the order of the lines
fn check_metrics(
    metrics: &[(String, MetricExpr)],
    lines: &[usize],
    inputs: &[(String, InputType)],
) -> Result<(), LawFileError> {
    for ((_, expr), line) in metrics.iter().zip(lines) {
        expr.check(inputs)
            .map_err(|error| LawFileError::InputType { line: *line, error })?;
    }
    Ok(())
}

/// `x-series <name> = <expression>` (the text after the keyword)
fn series_line(line: usize, rest: &str) -> Result<(String, SeriesExpr), LawFileError> {
    let (name, expr) = rest
        .split_once('=')
        .ok_or_else(|| LawFileError::InputType {
            line,
            error: TypeError("`x-series <name> = <expression>` expected".to_owned()),
        })?;
    let expr = SeriesExpr::parse(expr).map_err(|error| LawFileError::InputType { line, error })?;
    Ok((name.trim().to_owned(), expr))
}

/// `x-at-least <metric> <number>` (the text after the keyword): exactly a metric and a
/// number of a law file ([`law_number`](crate::runtime_parser::law_number))
fn floor_line(line: usize, rest: &str) -> Result<(String, f64), LawFileError> {
    let w: Vec<&str> = rest.split_whitespace().collect();
    match w.as_slice() {
        // a floor counts things: not negative
        [name, v] => crate::runtime_parser::law_number(v)
            .filter(|v| *v >= 0.0)
            .map(|v| ((*name).to_owned(), v)),
        _ => None,
    }
    .ok_or_else(|| LawFileError::InputType {
        line,
        error: TypeError("`x-at-least <metric> <number>` expected".to_owned()),
    })
}

/// a floor on a metric no x-metric line defines is a typo, not a declaration
fn check_floors(
    at_least_lines: &[(usize, String)],
    metrics: &[(String, MetricExpr)],
    series: &[(String, SeriesExpr)],
) -> Result<(), LawFileError> {
    if let Some((line, name)) = at_least_lines.iter().find(|(_, name)| {
        !metrics.iter().any(|(m, _)| m == name) && !series.iter().any(|(m, _)| m == name)
    }) {
        return Err(LawFileError::Declaration {
            line: *line,
            reason: format!("`x-at-least {name}` names no x-metric or x-series"),
        });
    }
    Ok(())
}

/// law file (`kind audit`) を監査の Law として読む: audit block の項と、`x-input` の行の型
///
/// 型は [`AuditLaw::law_id`](crate::law_id) に入る `#` 以降は注記として読まない
///
/// # Errors
///
/// audit block が無い・読めない時、`x-input` の型や `x-metric` の式が読めない時、同じ名前の
/// `x-input` / `x-metric` や同じ量の `x-at-least` が 2 度ある時
pub fn audit_law_from_file(text: &str) -> Result<crate::audit_law::AuditLaw, LawFileError> {
    let mut block: Option<String> = None;
    let mut done: Option<String> = None;
    let mut inputs = Vec::new();
    let mut metrics = Vec::new();
    let mut series: Vec<(String, SeriesExpr)> = Vec::new();
    let mut at_least = Vec::new();
    let mut at_least_lines: Vec<(usize, String)> = Vec::new();
    let mut metric_lines: Vec<usize> = Vec::new();
    check_text(text)?;
    // lines split only on LF (after check_text, a CR is only the one of a CR LF)
    for (n, raw) in text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .enumerate()
    {
        let line = raw.split('#').next().unwrap_or("").trim();
        if let Some(b) = block.as_mut() {
            if line == "end audit" {
                done = block.take();
            } else if !line.is_empty() {
                b.push_str(line);
                b.push('\n');
            }
            continue;
        }
        check_declaration(n + 1, raw.split('#').next().unwrap_or(""), line)?;
        if line == "begin audit" {
            // one audit block per law file: a second one is not read in place of the first
            if done.is_some() {
                return Err(LawFileError::Declaration {
                    line: n + 1,
                    reason: "a second `begin audit` block".to_owned(),
                });
            }
            block = Some(String::new());
        } else if let Some(rest) = line.strip_prefix("x-metric ") {
            let (name, expr) = metric_line(n + 1, rest)?;
            if metrics
                .iter()
                .any(|(m, _): &(String, MetricExpr)| *m == name)
                || series.iter().any(|(m, _)| *m == name)
            {
                return Err(LawFileError::Duplicate { line: n + 1, name });
            }
            metrics.push((name, expr));
            metric_lines.push(n + 1);
        } else if let Some(rest) = line.strip_prefix("x-series ") {
            let (name, expr) = series_line(n + 1, rest)?;
            if series.iter().any(|(m, _)| *m == name)
                || metrics
                    .iter()
                    .any(|(m, _): &(String, MetricExpr)| *m == name)
            {
                return Err(LawFileError::Duplicate { line: n + 1, name });
            }
            series.extend([(name, expr)]);
        } else if let Some(rest) = line.strip_prefix("x-at-least ") {
            let (name, v) = floor_line(n + 1, rest)?;
            if at_least.iter().any(|(m, _): &(String, f64)| *m == name) {
                return Err(LawFileError::Duplicate { line: n + 1, name });
            }
            at_least_lines.push((n + 1, name.clone()));
            at_least.push((name, v));
        } else if let Some(rest) = line.strip_prefix("x-input ") {
            let rest = rest.trim();
            let (name, ty) = rest.split_once(' ').unwrap_or((rest, ""));
            let ty = InputType::parse(ty)
                .map_err(|error| LawFileError::InputType { line: n + 1, error })?;
            if inputs.iter().any(|(m, _): &(String, InputType)| m == name) {
                return Err(LawFileError::Duplicate {
                    line: n + 1,
                    name: name.to_owned(),
                });
            }
            inputs.push((name.to_owned(), ty));
        }
    }
    check_metrics(&metrics, &metric_lines, &inputs)?;
    check_floors(&at_least_lines, &metrics, &series)?;
    let body = done.ok_or(LawFileError::NoAuditBlock)?;
    let mut law = crate::runtime_parser::parse_law(&body)
        .map_err(|e| LawFileError::Audit(format!("{e:?}")))?;
    for (name, ty) in inputs {
        law = law.with_input(&name, ty);
    }
    for (name, expr) in metrics {
        law = law.with_metric(&name, expr);
    }
    for (name, expr) in series {
        law = law.with_series(&name, expr);
    }
    for (name, v) in at_least {
        law = law.with_at_least(&name, v);
    }
    Ok(law)
}

/// 値を hash に書く (型の tag と中身、数は bit、文字列と列は長さ付き)
fn encode_json(h: &mut Sha256, v: &Json) {
    match v {
        Json::Null => h.update([0]),
        Json::Bool(b) => h.update([1, u8::from(*b)]),
        Json::Number(x) => {
            h.update([2]);
            h.update(x.to_bits().to_le_bytes());
        }
        Json::Text(t) => {
            h.update([3]);
            h.update((t.len() as u64).to_le_bytes());
            h.update(t.as_bytes());
        }
        Json::Array(xs) => {
            h.update([4]);
            h.update((xs.len() as u64).to_le_bytes());
            for x in xs {
                encode_json(h, x);
            }
        }
        Json::Object(kv) => {
            h.update([5]);
            h.update((kv.len() as u64).to_le_bytes());
            for (k, x) in kv {
                h.update((k.len() as u64).to_le_bytes());
                h.update(k.as_bytes());
                encode_json(h, x);
            }
        }
    }
}

/// 入力の読み方の指紋の case: `(型, request の inputs の JSON text, law の種類)`
///
/// inputs の key `v` を読む 型の照合だけでなく、JSON の読み (同じ key は後の方 / 桁あふれは
/// ±∞ / `NaN` `Infinity` は誤り / 入れ子は 512 段まで / escape / 孤立した surrogate は誤り)
/// と、監査と量の法則の扱いの違いを含む
fn input_reading_cases() -> Vec<(&'static str, String, LawKind)> {
    use LawKind::{Audit, Quantitative};
    const BUILDS: &str = "list of record(features: list of text, id: optional text)";
    let v = |value: &str| format!("{{\"v\":{value}}}");
    let mut cases: Vec<(&'static str, String, LawKind)> = [
        // identifier の判定が変わった 5 件と、その周り
        (
            BUILDS,
            r#"[{"features":["a"],"id":"x"},{"features":["b"]}]"#,
        ),
        (BUILDS, r#"[{"id":"x"},{"features":["b"],"id":"x"}]"#),
        (
            BUILDS,
            r#"[{"features":"a","id":"x"},{"features":["b"],"id":"x"}]"#,
        ),
        (BUILDS, r#"[7,{"features":["b"],"id":"x"}]"#),
        (
            BUILDS,
            r#"[{"features":["a",3],"id":"x"},{"features":["b"],"id":"x"}]"#,
        ),
        (
            BUILDS,
            r#"[{"features":["a"],"id":5},{"features":["b"],"id":5}]"#,
        ),
        (
            BUILDS,
            r#"[{"features":["a"],"id":null},{"features":["b"],"id":"x"}]"#,
        ),
        (BUILDS, "[]"),
        (BUILDS, r#""std""#),
        ("list of text", r#"["case-17","case-42"]"#),
        ("list of text", r#"["case-17",42]"#),
        ("list of text", "null"),
        ("number", "1e400"),
        ("number", "-1e400"),
        ("number", "true"),
        ("integer", "3.0"),
        ("integer", "2.5"),
        // escape と surrogate
        ("text", r#""\u0063ase-17\/\n""#),
        ("text", r#""\ud83d\ude00""#),
        ("text", r#""\ud800""#),
        // JSON に無い literal
        ("number", "Infinity"),
        ("number", "NaN"),
    ]
    .iter()
    .map(|(t, value)| (*t, v(value), Audit))
    .collect();
    // 400 桁の整数は ±∞ (数として読み、double に収まらない)
    cases.push(("number", v(&format!("1{}", "0".repeat(399))), Audit));
    // 同じ key は後の方を読む
    cases.push(("text", r#"{"v":1,"v":"x"}"#.to_owned(), Audit));
    cases.push(("text", r#"{"v":"x","v":1}"#.to_owned(), Audit));
    // 型に合わない値: 監査は測られていない、量の法則は拒否
    for kind in [Audit, Quantitative] {
        cases.push(("number", v(r#""2.5""#), kind));
        cases.push(("number", v("2.5"), kind));
    }
    // 入れ子: request の object を 1 段目として 512 段までは読む、513 段は誤り
    for depth in [MAX_DEPTH, MAX_DEPTH + 1] {
        let inner = depth - 1;
        cases.push(("text", v(&("[".repeat(inner) + &"]".repeat(inner))), Audit));
    }
    cases
}

/// 入力の読み方の指紋 — **振る舞いから計算する**
///
/// 固定の case ([`input_reading_cases`]) を request と同じ経路 ([`parse_json`] → key の
/// 値 → [`read`]) で読み、読めたか・どう読んだか (読んだ値そのもの) を hash する
/// ⚠️ 読み方 (入力全体で判定する / `null` は欠けていない / ∞ は数でない / 同じ key は
/// 後の方 / 監査は測られていない・量の法則は拒否 / 入れ子の上限 / escape) のどれを
/// 変えても結果の並びが変わり、この値も変わる
///
/// # Panics
///
/// 固定の型が読めない時 (型は定数なので起きない、試験が確かめる)
#[must_use]
pub fn input_reading_fingerprint() -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"lol.input-reading.2");
    for (ty, text, kind) in input_reading_cases() {
        let t = InputType::parse(ty).expect("fingerprint type parses");
        let canon = t.canonical();
        h.update((canon.len() as u64).to_le_bytes());
        h.update(canon.as_bytes());
        h.update((text.len() as u64).to_le_bytes());
        h.update(text.as_bytes());
        h.update([u8::from(kind == LawKind::Quantitative)]);
        match parse_json(&text) {
            Err(_) => h.update([0]),
            Ok(req) => match read("v", &t, req.get("v"), kind) {
                Read::Value(x) => {
                    h.update([1]);
                    encode_json(&mut h, x);
                }
                Read::NotMeasured => h.update([2]),
                Read::Rejected(_) => h.update([3]),
            },
        }
    }
    h.finalize().into()
}

/// JSON text of a text: `"` and `\\` preceded by `\\`, a character below U+0020 as `\\u` and four
/// lower-case hex digits (conformance/TASK.md "The measured arithmetic semantics")
#[must_use]
pub fn json_text(s: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                // String への write は失敗しない
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// JSON text of an answer's outputs (text, booleans, null and objects of them)
pub fn write_json(v: &Json, out: &mut String) {
    use std::fmt::Write as _;
    match v {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Json::Text(t) => out.push_str(&json_text(t)),
        Json::Number(x) => {
            let _ = write!(out, "{x}");
        }
        Json::Array(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                write_json(x, out);
            }
            out.push(']');
        }
        Json::Object(kv) => {
            out.push('{');
            for (i, (k, x)) in kv.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                out.push_str(&json_text(k));
                out.push_str(": ");
                write_json(x, out);
            }
            out.push('}');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BUILDS: &str = "list of record(features: list of text, id: optional text)";

    fn ty(s: &str) -> InputType {
        InputType::parse(s).expect("type")
    }

    fn js(s: &str) -> Json {
        parse_json(s).expect("json")
    }

    #[test]
    fn one_bad_part_makes_the_whole_input_not_match() {
        let b = ty(BUILDS);
        assert!(b.matches(&js(r#"[{"features":["a"],"id":"x"},{"features":[]}]"#)));
        for bad in [
            r#"[{"features":["a"],"id":"x"},7]"#,
            r#"[{"features":["a"],"id":"x"},{"id":"x"}]"#,
            r#"[{"features":["a"],"id":"x"},{"features":"b"}]"#,
            r#"[{"features":["a"],"id":"x"},{"features":["b",3]}]"#,
            r#"[{"features":["a"],"id":"x"},{"features":["b"],"id":5}]"#,
            r#""std""#,
        ] {
            assert!(!b.matches(&js(bad)), "{bad}");
        }
    }

    #[test]
    fn null_is_not_absent() {
        let b = ty(BUILDS);
        assert!(b.matches(&js(r#"[{"features":["a"]}]"#)));
        assert!(!b.matches(&js(r#"[{"features":["a"],"id":null}]"#)));
    }

    #[test]
    fn audit_and_quantitative_reads_differ_only_for_a_bad_value() {
        let t = ty("number");
        let good = js("2.5");
        let bad = js("\"2.5\"");
        assert_eq!(
            read("x", &t, Some(&good), LawKind::Audit),
            Read::Value(&good)
        );
        assert_eq!(
            read("x", &t, Some(&good), LawKind::Quantitative),
            Read::Value(&good)
        );
        assert_eq!(read("x", &t, Some(&bad), LawKind::Audit), Read::NotMeasured);
        assert!(matches!(
            read("x", &t, Some(&bad), LawKind::Quantitative),
            Read::Rejected(_)
        ));
        assert_eq!(
            read("x", &t, None, LawKind::Quantitative),
            Read::NotMeasured
        );
    }

    #[test]
    fn the_canonical_text_reads_back_to_the_same_type() {
        for s in [
            BUILDS,
            "list of list of integer",
            "record( a:text ,b:  optional number )",
        ] {
            let t = ty(s);
            assert_eq!(ty(&t.canonical()), t, "{s}");
        }
        assert_eq!(
            ty("record( a:text ,b:  optional number )").canonical(),
            "record(a: text, b: optional number)"
        );
    }

    #[test]
    fn malformed_types_are_rejected() {
        for bad in [
            "",
            "texts",
            "list text",
            "record(a text)",
            "record(a: text",
            "record(a: text, a: text)",
            "record()",
            "text text",
            "list of",
            "record(: text)",
        ] {
            assert!(InputType::parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn json_edge_cases() {
        assert_eq!(js(r#"{"a":1,"a":2}"#).get("a"), Some(&Json::Number(2.0)));
        assert_eq!(js(r#""\ud83d\ude00""#), Json::Text("\u{1f600}".to_owned()));
        assert_eq!(js(" [ ] "), Json::Array(Vec::new()));
        for bad in [
            "",
            "01",
            "1.",
            "-",
            "[1,]",
            "{\"a\"}",
            "\"\\ud800\"",
            "nul",
            "[1] 2",
            "\"a\u{1}\"",
        ] {
            assert!(parse_json(bad).is_err(), "{bad:?}");
        }
        let deep = "[".repeat(MAX_DEPTH + 1) + &"]".repeat(MAX_DEPTH + 1);
        assert!(parse_json(&deep).is_err());
    }

    #[test]
    fn each_fingerprint_case_reads_as_decided() {
        // 期待は TASK.md の規則から手で書いた (読み方を変えるとここと pin の両方が red)
        let expected = [
            "value", "not", "not", "not", "not", "not", "not", "value", "not", // builds
            "value", "not", "not", // list of text
            "not", "not", "not", "value", "not", // number / integer
            "value", "value", "error", // escape / surrogate pair / lone surrogate
            "error", "error", // Infinity / NaN literal
            "not",   // 400-digit integer is infinite
            "value", "not", // duplicate key: the last one
            "not", "value", "rejected",
            "value", // audit / quantitative on a bad and a good value
            "not", "error", // depth 512 is read (and a list is not text), 513 is an error
        ];
        let got: Vec<&str> = input_reading_cases()
            .into_iter()
            .map(|(ty, text, kind)| {
                let t = InputType::parse(ty).expect("type");
                parse_json(&text).map_or("error", |req| match read("v", &t, req.get("v"), kind) {
                    Read::Value(_) => "value",
                    Read::NotMeasured => "not",
                    Read::Rejected(_) => "rejected",
                })
            })
            .collect();
        assert_eq!(got, expected);
    }

    /// (count, sets, ids, n, k) of one derivation case
    type Row = (
        Option<f64>,
        Option<f64>,
        Option<f64>,
        Option<f64>,
        Option<Vec<&'static str>>,
    );

    #[test]
    fn each_derivation_case_measures_as_decided() {
        // (count, sets, ids, n, k) written from the rules (TASK.md), not from the code
        let none = None;
        let expected: [Row; 13] = [
            (Some(2.0), Some(2.0), Some(1.0), none, None),
            (Some(2.0), Some(0.0), Some(2.0), none, None), // {x} twice: 1 set, below 2
            (Some(2.0), Some(0.0), Some(1.0), none, None), // order inside a set is ignored
            (Some(2.0), Some(2.0), Some(2.0), none, None), // "1" / "01" and "1" / "1.0" differ
            (Some(2.0), Some(2.0), none, none, None),      // an id absent: ids not measured
            (Some(2.0), Some(0.0), Some(1.0), none, None), // empty sets: 1 set
            (Some(0.0), Some(0.0), Some(0.0), none, None), // empty list: 0 everywhere
            (none, Some(0.0), none, none, None),           // a number id breaks the type of b
            (none, Some(0.0), none, none, None),           // b is text
            (none, Some(0.0), none, none, None),           // b absent
            (Some(1.0), Some(0.0), Some(1.0), none, None), // sets / ids in the request ignored
            (none, Some(0.0), none, none, None),           // count / ids in the request, b absent
            (
                Some(0.0),
                Some(0.0),
                Some(0.0),
                Some(4.0),
                Some(vec!["p", "q"]),
            ),
        ];
        for ((law_text, inputs), want) in DERIVATION_CASES.iter().zip(expected) {
            let law = audit_law_from_file(law_text).expect("law");
            let m = measurements(&law, &parse_json(inputs).expect("inputs"));
            let k = m
                .range("k")
                .map(|r| r.iter().map(String::as_str).collect::<Vec<_>>());
            let got = (
                m.number("count"),
                m.number("sets"),
                m.number("ids"),
                m.number("n"),
                k,
            );
            assert_eq!(got, want, "{inputs}");
        }
    }

    #[test]
    fn a_declaration_made_twice_does_not_read() {
        let law = |extra: &str| {
            audit_law_from_file(&format!(
                "x-input b list of record(f: list of text)\nx-metric n = count(b)\nx-at-least n 1\n{extra}begin audit\naudit a\nevidence n\nend audit\n"
            ))
        };
        assert!(law("").is_ok());
        for extra in [
            "x-metric n = count(b)\n",
            "x-metric n = distinct(set(b[].f))\n",
            "x-at-least n 1\n",
            "x-at-least n 2\n",
            "x-input b list of text\n",
        ] {
            assert!(
                matches!(law(extra), Err(LawFileError::Duplicate { .. })),
                "{extra}"
            );
        }
    }

    #[test]
    fn a_declaration_line_reads_only_in_its_one_form() {
        let ok =
            "x-input b list of record(f: list of text)\nx-metric n = count(b)\nx-at-least n 1\n";
        let law = |decls: &str| {
            audit_law_from_file(&format!(
                "{decls}begin audit\naudit a\nevidence n\nend audit\n"
            ))
        };
        assert!(law(ok).is_ok());
        assert!(law(&format!("{ok}# x-foo in a comment\n   # X-Metric too\n")).is_ok());
        // a floor is not negative (a malformed number, not a malformed declaration line)
        assert!(matches!(
            law(&ok.replace("x-at-least n 1", "x-at-least n -1")),
            Err(LawFileError::InputType { .. })
        ));
        assert!(law(&ok.replace("x-at-least n 1", "x-at-least n -0")).is_ok());
        for bad in [
            ok.replace("x-metric n", "x-metric\tn"),
            ok.replace("x-input b", "x-input\tb"),
            ok.replace("x-at-least n", "x-at-least\tn"),
            ok.replace("x-metric n", "x-metric  n"),
            ok.replace("x-metric n", "x-metric\u{a0}n"),
            format!("{ok}x-foo n 1\n"),
            format!("{ok}x-metrics t = count(b)\n"),
            format!("{ok}x-at-least t 2\n"),
            format!("{ok}x-metric\n"),
            // the prefix is reserved: leading space, a tab indent, uppercase
            format!("  {ok}"),
            format!("\t{ok}"),
            ok.replace("x-metric n", "X-metric n"),
            ok.replace("x-at-least", "X-AT-LEAST"),
            format!("{ok}X-foo 1\n"),
        ] {
            assert!(
                matches!(law(&bad), Err(LawFileError::Declaration { .. })),
                "{bad:?}: {:?}",
                law(&bad)
            );
        }
    }

    #[test]
    fn only_tab_lf_and_cr_lf_among_controls_and_no_format_characters() {
        let ok = "x-input b list of record(f: list of text)\nx-metric n = count(b)\nbegin audit\naudit a\nevidence n\nend audit\n";
        assert!(audit_law_from_file(ok).is_ok());
        assert!(audit_law_from_file(&ok.replace('\n', "\r\n")).is_ok());
        // TAB is allowed (in a comment, or around the clauses of the audit block)
        assert!(audit_law_from_file(&format!("{ok}#\tnote\n")).is_ok());
        for bad in [
            format!("\u{feff}{ok}"),
            ok.replace("x-metric", "\u{feff}x-metric"),
            ok.replace('\n', "\r"),
            ok.replacen('\n', "\r", 1),
            format!("{ok}\r"),
            // other controls and separators, also as line ends and inside comments
            ok.replacen('\n', "\u{b}", 1),
            ok.replacen('\n', "\u{c}", 1),
            ok.replacen('\n', "\u{1c}", 1),
            ok.replacen('\n', "\u{85}", 1),
            ok.replacen('\n', "\u{2028}", 1),
            ok.replacen('\n', "\u{2029}", 1),
            format!("{ok}# a\u{200b}b\n"),
            format!("{ok}# nul \u{0}\n"),
            // the reserved prefix in a compatibility form
            ok.replace("x-metric", "\u{ff58}-metric"),
            ok.replace("x-metric", "x\u{ff0d}metric"),
            ok.replace("x-metric", "\u{2179}-metric"),
        ] {
            assert!(
                matches!(
                    audit_law_from_file(&bad),
                    Err(LawFileError::Declaration { .. })
                ),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn metric_expressions_parse_and_read_back() {
        for (text, canon) in [
            ("count(b)", "count(b)"),
            (" distinct( b[].id ) ", "distinct(b[].id)"),
            ("distinct(set(b[].f))", "distinct(set(b[].f))"),
        ] {
            let e = MetricExpr::parse(text).expect(text);
            assert_eq!(e.canonical(), canon);
            assert_eq!(MetricExpr::parse(&e.canonical()), Ok(e));
        }
        for bad in [
            "count()",
            "count(b[].f)",
            "distinct(b)",
            "distinct(set(b))",
            "sum(b)",
            "distinct(b[].)",
            "distinct(set(b[].f)",
        ] {
            assert!(MetricExpr::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_fingerprint_cases_all_parse() {
        // panics inside input_reading_fingerprint otherwise
        let _ = input_reading_fingerprint();
    }

    #[test]
    fn overflowing_literals_are_infinite_and_not_numbers() {
        assert_eq!(parse_json("1e400"), Ok(Json::Number(f64::INFINITY)));
        assert_eq!(parse_json("-1e400"), Ok(Json::Number(f64::NEG_INFINITY)));
        assert!(!InputType::Number.matches(&Json::Number(f64::INFINITY)));
    }
}
