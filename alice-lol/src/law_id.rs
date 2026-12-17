//! Law の識別子 — 同じ主張に同じ名前を付ける.
//!
//! Law は「何が成立すべきか」の記述なので、**保存した Law と評価する Law が同じものか**を
//! 言えなければ、保存・配布・検証が成立しない その名前を作るのが [`LawIdHasher`] で、
//! `alice-zip` が信号の法則に対して既に持っている仕組みと同じ形に揃えている
//! ([`LAW_ID_DOMAIN`] を共有し、種類ごとの tag を足す)
//!
//! # 識別子に何を含めるか
//!
//! 1. **domain** ([`LAW_ID_DOMAIN`]) — 他の用途の hash と衝突させない
//! 2. **種類** (`*_LAW_KIND`) — 別の種類の Law が偶然同じ byte 列を書いても分かれる
//! 3. **算術の世代** ([`LOL_SEMANTICS_ID`]) — ⚠️ **同じ text でも評価する算術が違えば
//!    別の答えが出る**ので、別の Law として扱う 算術はこの crate が呼ぶ alice-det-math の関数
//!    ([`DET_MATH_PINS`]) と、この crate 自身の判定の pin で表す
//! 4. **主張そのもの** — 名前・項・値・単位
//!
//! # なぜ長さを前置するか
//!
//! ⚠️ 長さを付けずに byte 列を繋ぐと `["ab", "c"]` と `["a", "bc"]` が同じ hash になり、
//! **別の Law が同じ名前を名乗る** [`LawIdHasher`] は値ごとに型 tag と長さを書くので、
//! `u32 5` と `u64 5`、空の項と項の不在も分かれる
//! (`tests/law_id_oracle.rs` がこの 4 つを固定している)
//!
//! # 識別子が振る舞いから drift しないこと
//!
//! [`LOL_SEMANTICS_ID`] は定数だが、[`LOL_SEMANTICS_PINS`] の fold と一致することを
//! oracle が検査する ⚠️ さらに pin の値自体を**振る舞いから計算**している
//! ([`audit_verdict_order_fingerprint`]) ので、判定順序を変えると pin が合わなくなり
//! 定数を直すまで red になる **文字列の hash を pin にすると、振る舞いを変えても
//! 気付けない**ので採らない
//!
//! ## 再記録する順序
//!
//! 意図して振る舞いを変えた時は **pin の値を先に**直し、そのあとで
//! [`LOL_SEMANTICS_ID`] を再計算する 逆順にすると、fold が古い pin を読むので
//! 同じ値が出てしまい「識別子が変化に気付かなかった」ように見える
//!
//! # 既知の限界
//!
//! ⚠️ **式は text として識別される**ので、`a*b + a*c` と `a*(b+c)` は別の名前になる
//! 意味が同じ式に同じ名前を付けるには式の正規形が要るが、それは**この識別子の上に載る**
//! 層で、ここでは扱わない
//!
//! # まだ識別子を持たない 2 種類と、その理由
//!
//! ⚠️ **幾何の制約** ([`crate::law::Constraint`]) — `SdfNode` の正規形は `emit::to_lol` だが
//! これは失敗しうるので戻り値が `Result` になり、他と形が変わる 設計を分けて別途足す
//!
//! ⚠️ **研究の法則** ([`crate::research_law::ResearchLaw`]) — 式 (`LawExpr`) に canonical な
//! text 形が無い `describe()` は**提示用**の文字列なので、label を変えただけで識別子が
//! 変わる脆い名前になる ⇒ **式の正規形を決めてから**足す
//! (同じ意味の式に同じ名前を付ける話と同じ問題なので、まとめて扱うのが筋)

use sha2::{Digest, Sha256};

use crate::audit_law::{AuditLaw, Clause, Measurements};
use crate::research_law::Unit;

/// 信号の法則と共有する domain 分離子 (`alice-zip` の定義をそのまま使う)
pub use alice_zip::law::LAW_ID_DOMAIN;

/// 監査の Law の種類 tag
pub const AUDIT_LAW_KIND: &[u8] = b"lol.law.audit";

/// 研究の Law の種類 tag ([`ResearchLaw::law_id`](crate::research_law::ResearchLaw::law_id))
pub const RESEARCH_LAW_KIND: &[u8] = b"lol.law.research/v1";

/// 値の型 tag `u32 5` と `u64 5` を分けるために、長さの前に 1 byte 書く
mod tag {
    pub const BYTES: u8 = 1;
    pub const U32: u8 = 2;
    pub const U64: u8 = 3;
    pub const F64: u8 = 4;
    pub const STR: u8 = 5;
}

/// 算術と判定の意味論の pin `(名前, その振る舞いの指紋)`
///
/// ⚠️ 値は**振る舞いから計算**する (oracle が各 entry を再計算して突合する)
/// 名前を足したら [`LOL_SEMANTICS_ID`] を再計算する (module doc の「再記録する順序」)
pub const LOL_SEMANTICS_PINS: &[(&str, [u8; 32])] = &[
    // この crate が呼ぶ alice-det-math の関数 ([`DET_MATH_PINS`]、同じ順) 呼ぶ関数の振る舞いが
    // 変われば本 crate の識別子も変わる 呼ばない関数の変化では動かない
    ("alice-det-math::atan2", DET_MATH_PINS[0].1),
    ("alice-det-math::atan2_64", DET_MATH_PINS[1].1),
    ("alice-det-math::cos64", DET_MATH_PINS[2].1),
    ("alice-det-math::exp64", DET_MATH_PINS[3].1),
    ("alice-det-math::ln64", DET_MATH_PINS[4].1),
    ("alice-det-math::powf64", DET_MATH_PINS[5].1),
    ("alice-det-math::powi", DET_MATH_PINS[6].1),
    ("alice-det-math::sin64", DET_MATH_PINS[7].1),
    ("alice-det-math::sin_cos", DET_MATH_PINS[8].1),
    ("alice-det-math::sqrt64", DET_MATH_PINS[9].1),
    ("alice-det-math::tan", DET_MATH_PINS[10].1),
    // 監査の判定順序 (証拠 -> 成立範囲 -> 期待値) 順序は verdict を変えるので意味論
    (
        "audit verdict order: evidence -> ranges -> expectations",
        hex32("14e30eaa97ad76260f022b28f4fc15f06f9df779256439078289400b8ce11e64"),
    ),
    // 入力の読み方 (型を持つ x-input、型に合わない値は入力全体が合わない) 読み方は
    // 同じ request に対する判定を変えるので意味論
    (
        "input reading: whole-input typed x-input",
        hex32("1bf362f10e2fff2a3a620df006515f08940c4770037cfe70ee3354a5c1466f50"),
    ),
    // 研究 Law の式の関数 (exp / ln / sqrt / sin / cos / atan2 / min / max) と引数の数
    // 関数の値と読める式が変われば、同じ law file の判定が変わる
    (
        "research expressions: functions and argument counts",
        hex32("ee1b39dde2b1e577892f19daee2fb514a7b43f56be7d2211061de1ddac28fad3"),
    ),
    // 監査の量の導出 (x-metric の count / distinct / set、x-at-least、x-metric の名前を
    // request から読まない) 導出は同じ request に対する判定を変える
    (
        "audit derivations: count / distinct / set, x-at-least",
        hex32("4ad8aec627d25fe2512d66cdff5827f2c384a596b074b0e339cda37954ee9fc3"),
    ),
    // 単位記号とその次元・SI への係数 ([`unit_fingerprint`]) 入力は評価の前に係数で SI に直るので、
    // 係数が変われば同じ law file の同じ request に対する答えが変わる = 意味論
    (
        "research units: symbols, dimensions and SI factors",
        hex32("d4a88b0a8049ccc6b322e5c204674bb63a27981ebe39e33af9185a9b8bbd8ee8"),
    ),
];

/// この crate が呼ぶ alice-det-math の関数 (ALICE-Law の `scripts/fold_set_check.py` が source の
/// 呼び出しと比べ、書く)
pub const DET_MATH_FUNCTIONS: &[&str] = &[
    "atan2", "atan2_64", "cos64", "exp64", "ln64", "powf64", "powi", "sin64", "sin_cos", "sqrt64",
    "tan",
];

/// [`DET_MATH_FUNCTIONS`] の各関数の識別子 (`alice_det_math::function_pin`、同じ順)
///
/// 解決した alice-det-math でどれかが動くと compile が止まる (下の `assert_function_pins`) ので、別の bit から
/// 作った識別子を名乗ることはない 呼ばない関数が動いても何も変わらない
/// [`LOL_SEMANTICS_PINS`] と [`crate::geometry_id::LOL_GEOMETRY_SEMANTICS_PINS`] の
/// `alice-det-math::<関数>` の行がこの値を畳む
pub const DET_MATH_PINS: &[(&str, [u8; 32])] = &[
    (
        "atan2",
        hex32("f1227770b42015176d620dba415653be1a14b9708624f4f70594011c54fef376"),
    ),
    (
        "atan2_64",
        hex32("ccdc96ba060eea7bb72fb909e5b64608812abb708f77cc59b820d8db8bd2e416"),
    ),
    (
        "cos64",
        hex32("d9cf0bbeda9dbf12a0c98e913ce75b6f5a404c8ff6bac44aee88269f8f05bb75"),
    ),
    (
        "exp64",
        hex32("f87502b37c757ae5ea59a3cc991d02c3fe19ff3c75c9edd294216055372bf2a8"),
    ),
    (
        "ln64",
        hex32("51c11488d360bb972761d2cecf192c173249f846f8127ef950e580b99a590cdc"),
    ),
    (
        "powf64",
        hex32("b3b442523e6ddfcc344c5923864caa7d342d0fe0757f0ab1371149cd41a6ad2e"),
    ),
    (
        "powi",
        hex32("d3d76ba59208f7b0151ccde9b63043f538bc6b7737d1f16ff02d918f5806be45"),
    ),
    (
        "sin64",
        hex32("9d31aa70c38253a2ca1d1c7849f0a650c7ac1a15f8a594d10ad2c9b69c62b2ea"),
    ),
    (
        "sin_cos",
        hex32("025acd2cdc900eff683e39ef1e71de115dafe8da8a1a4b02847b41d75cbd130f"),
    ),
    (
        "sqrt64",
        hex32("051b24b99798891af42895e889ecb5add515496fc771ba5637a830f8f645988d"),
    ),
    (
        "tan",
        hex32("6b715b71c6fee0f708eee391597b2626737555f32610d75539b23fe5eb35e22b"),
    ),
];

const _: () = alice_det_math::assert_function_pins(DET_MATH_PINS);

/// [`LOL_SEMANTICS_PINS`] の fold ⚠️ 定数と fold の一致は oracle が検査する
/// (`tests/semantics_id_from_function_pins.rs`)
pub const LOL_SEMANTICS_ID: [u8; 32] =
    hex32("195689011017485f52a5e9b20fa4d1782aa2c56e359881893e61123c53595755");

/// 以前の世代の [`LOL_SEMANTICS_ID`] のうち、今と同じ bit を出すと確かめたもの
///
/// ⚠️ literal で書くのは、識別子の移動の検査 (`scripts/id_move_check.py`) が literal を抜いて
/// `previous-tests` が落ちることを確かめるため alice-det-math の識別子全体を畳んでいた世代
/// (0.5.0 / 0.5.1 / 0.5.2 at 2d01c63f の `403359f6…` / `d81c2cbb…` / `c71fed08…`) は入れない: その版が
/// 書いたものを読み、その版自身の結果と bit で一致する試験 (版をまたぐ oracle) が無い 戻すのは
/// その試験を置いた時だけ
pub const PREVIOUS_LOL_SEMANTICS_IDS: &[[u8; 32]] = &[];

/// 保存された LOL の識別子を分類する ([`LOL_SEMANTICS_ID`] なら `Verified`、
/// [`PREVIOUS_LOL_SEMANTICS_IDS`] にあれば `VerifiedPrevious`、それ以外は `Mismatch`)
pub fn check_lol_semantics(id: &[u8; 32]) -> alice_det_math::SemanticsCheck {
    classify(id, &LOL_SEMANTICS_ID, PREVIOUS_LOL_SEMANTICS_IDS)
}

pub(crate) fn classify(
    id: &[u8; 32],
    current: &[u8; 32],
    previous: &[[u8; 32]],
) -> alice_det_math::SemanticsCheck {
    if id == current {
        alice_det_math::SemanticsCheck::Verified
    } else if let Some(p) = previous.iter().find(|p| *p == id) {
        alice_det_math::SemanticsCheck::VerifiedPrevious(*p)
    } else {
        alice_det_math::SemanticsCheck::Mismatch
    }
}

/// 16 進 64 文字を 32 byte に (const 文脈で書けるようにするため)
///
/// # Panics
///
/// 64 文字の 16 進でない時に compile 時 panic する
#[must_use]
pub const fn hex32(s: &str) -> [u8; 32] {
    let b = s.as_bytes();
    assert!(b.len() == 64, "32 byte = 16 進 64 文字");
    let mut out = [0_u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = (nibble(b[i * 2]) << 4) | nibble(b[i * 2 + 1]);
        i += 1;
    }
    out
}

const fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => panic!("16 進でない文字"),
    }
}

/// [`LOL_SEMANTICS_PINS`] から意味論の識別子を作る
#[must_use]
pub fn fold_semantics_pins(pins: &[(&str, [u8; 32])]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(LAW_ID_DOMAIN);
    h.update(b"lol.semantics");
    for (name, id) in pins {
        length_prefixed(&mut h, name.as_bytes());
        h.update(id);
    }
    h.finalize().into()
}

/// 監査の判定順序の指紋 — **振る舞いから計算する**
///
/// 固定の Law と固定の実測列に対する判定の並びを hash する
/// ⚠️ 判定順序 (証拠 -> 成立範囲 -> 期待値) を入れ替えると並びが変わるので、
/// この値も変わる = pin が振る舞いを本当に名乗っている
///
/// 実測列は判定順序のほかに、**証拠の読み方** (有限で 0 より大きい数) と
/// **成立範囲の読み方** (集合) を区別する case を含む どちらかの読み方を変えると
/// 判定の並びが変わり、pin が合わなくなる
#[must_use]
pub fn audit_verdict_order_fingerprint() -> [u8; 32] {
    let law = AuditLaw::new(
        "fingerprint".to_owned(),
        vec![
            Clause::Evidence {
                metric: "n".to_owned(),
            },
            Clause::Expect {
                metric: "bad".to_owned(),
                value: 0.0,
                tolerance: 0.0,
            },
            Clause::Range {
                key: "k".to_owned(),
                values: vec!["1".to_owned(), "2".to_owned()],
            },
        ],
    );
    // 「どの不成立を先に報告するか」が出る実測列
    let cases = [
        // 何も測れていない (証拠なし)
        Measurements::new(),
        // 数えたが 0 件 + 期待値も 0 ⚠️ 順序が逆なら Supports に倒れる
        Measurements::new()
            .with_number("n", 0.0)
            .with_number("bad", 0.0)
            .with_range("k", &["1", "2"]),
        // 成立範囲が消えている + 期待値も外れている (どちらを先に報告するか)
        Measurements::new()
            .with_number("n", 3.0)
            .with_number("bad", 1.0),
        // すべて満たす
        Measurements::new()
            .with_number("n", 3.0)
            .with_number("bad", 0.0)
            .with_range("k", &["1", "2"]),
        // 負の件数は証拠にならない (有限で 0 より大きい数だけが証拠)
        // ⚠️ `!= 0` を証拠とする読み方では Supports に倒れる
        Measurements::new()
            .with_number("n", -1.0)
            .with_number("bad", 0.0)
            .with_range("k", &["1", "2"]),
        // 成立範囲は集合 (重複は判定に影響しない)
        // ⚠️ 重複を残す読み方では ParameterUpdate に倒れる
        Measurements::new()
            .with_number("n", 3.0)
            .with_number("bad", 0.0)
            .with_range("k", &["2", "1", "2"]),
        // 期待値の実測が有限でない (NaN) のは測られていないのと同じ
        // ⚠️ 検査しない読み方では `(NaN - 0).abs() > 0` が false で Supports に倒れる
        Measurements::new()
            .with_number("n", 3.0)
            .with_number("bad", f64::NAN)
            .with_range("k", &["1", "2"]),
    ];
    let mut h = Sha256::new();
    h.update(LAW_ID_DOMAIN);
    h.update(b"lol.audit.verdict-order");
    for m in &cases {
        length_prefixed(&mut h, law.evaluate(m).to_string().as_bytes());
    }
    h.finalize().into()
}

/// 単位記号の指紋 — **振る舞いから計算する**
///
/// 表の記号を 1 つずつ [`Unit::parse`] に通し、(記号, 7 次元の指数, SI への係数) を hash する
/// ⚠️ 係数・次元・記号の集合のどれを変えてもこの値が変わる = pin が振る舞いを本当に名乗っている
/// (記号の名前は表から取り、値は parser から取るので、表に行を足すだけでも動く)
///
/// 合成 (`m/s^2` / `J/(mol*K)` / `deg/s`) と、未知の綴りを**読まない**ことも同じ hash に入れる
/// ⚠️ `deg` と `rad` はどちらも無次元なので、次元の検査では区別が付かない 区別するのは係数だけで、
/// その係数が評価の前に値をラジアンに直す ⇒ **度で書いた法則の三角関数が合う**のはこの係数のため
#[must_use]
pub fn unit_fingerprint() -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(LAW_ID_DOMAIN);
    h.update(b"lol.research.units");
    h.update((crate::research_law::UNIT_TABLE.len() as u64).to_le_bytes());
    for (name, _, _) in crate::research_law::UNIT_TABLE {
        let unit = Unit::parse(name).expect("every symbol of the table parses");
        length_prefixed(&mut h, name.as_bytes());
        for e in unit.dimension().exponents() {
            h.update(e.to_le_bytes());
        }
        h.update(unit.scale().to_bits().to_le_bytes());
    }
    // 合成と拒否 (読める物と読めない物の境目も意味論)
    for text in ["1", "m/s^2", "J/(mol*K)", "deg/s", "rad^2"] {
        let unit = Unit::parse(text).expect("the composites parse");
        length_prefixed(&mut h, text.as_bytes());
        for e in unit.dimension().exponents() {
            h.update(e.to_le_bytes());
        }
        h.update(unit.scale().to_bits().to_le_bytes());
    }
    for text in ["degree", "DEG", "radian", "°"] {
        length_prefixed(&mut h, text.as_bytes());
        h.update([u8::from(Unit::parse(text).is_err())]);
    }
    h.finalize().into()
}

fn length_prefixed(h: &mut Sha256, bytes: &[u8]) {
    h.update((bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}

/// Law の識別子を組み立てる **道具** (識別子そのものではない)
///
/// 値ごとに型 tag と長さを書くので、連結が曖昧にならない (module doc 参照)
/// 下流が自分の種類の Law に識別子を付ける時も、同じ domain で作れるよう公開している
///
/// # 実装していない trait とその理由
///
/// * `PartialEq` / `Eq` / `Ord` — 途中状態の道具なので比較に意味が無い
///   (比べるのは [`finish`](Self::finish) が返す `[u8; 32]`)
/// * `Display` — 人間に見せる形が無い (見せるのは確定した識別子)
/// * `Default` — 種類と算術の世代を宣言しない識別子は意味を持たないので、
///   既定値を作れてはいけない
/// * `From` / `AsRef` / `Deref` — 内側の hash 実装を API に出さないため
///   (出すと hash を差し替えられなくなる)
#[derive(Debug, Clone)]
pub struct LawIdHasher(Sha256);

impl LawIdHasher {
    /// 種類と算術の世代を宣言して始める
    #[must_use]
    pub fn new(kind: &[u8], semantics_id: &[u8; 32]) -> Self {
        let mut h = Sha256::new();
        h.update(LAW_ID_DOMAIN);
        length_prefixed(&mut h, kind);
        h.update(semantics_id);
        Self(h)
    }

    /// 生の byte 列
    #[must_use]
    pub fn bytes(mut self, v: &[u8]) -> Self {
        self.0.update([tag::BYTES]);
        length_prefixed(&mut self.0, v);
        self
    }

    /// 文字列 (`bytes` と別の tag を使うので、同じ中身でも混ざらない)
    #[must_use]
    pub fn str(mut self, v: &str) -> Self {
        self.0.update([tag::STR]);
        length_prefixed(&mut self.0, v.as_bytes());
        self
    }

    /// 32 bit 整数
    #[must_use]
    pub fn u32(mut self, v: u32) -> Self {
        self.0.update([tag::U32]);
        self.0.update(v.to_le_bytes());
        self
    }

    /// 64 bit 整数
    #[must_use]
    pub fn u64(mut self, v: u64) -> Self {
        self.0.update([tag::U64]);
        self.0.update(v.to_le_bytes());
        self
    }

    /// 浮動小数点 bit で識別する
    ///
    /// ⚠️ `-0.0` と `0.0` は `==` では等しいが、値としては別物なので分ける
    /// ⚠️ 逆に NaN は payload が違っても「判定できない」という同じ意味なので揃える
    #[must_use]
    pub fn f64(mut self, v: f64) -> Self {
        self.0.update([tag::F64]);
        let bits = if v.is_nan() {
            f64::NAN.to_bits()
        } else {
            v.to_bits()
        };
        self.0.update(bits.to_le_bytes());
        self
    }

    /// 識別子を確定する
    #[must_use]
    pub fn finish(self) -> [u8; 32] {
        self.0.finalize().into()
    }
}

impl AuditLaw {
    /// この監査 Law の識別子
    ///
    /// 名前と項 (順序を含む) と型を持つ入力と算術の世代から決まる
    ///
    /// 型を持つ入力が無い Law では、同じ `semantics_id` のもとで入力の型を入れる前と同じ値
    /// (入力の列は項の後に、1 つ以上ある時だけ tag 3 で書く 項の数を先に書いているので
    /// 境界は曖昧にならない) ⚠️ `semantics_id` が変われば、どの Law の識別子も変わる
    #[must_use]
    pub fn law_id(&self, semantics_id: &[u8; 32]) -> [u8; 32] {
        let mut e = LawIdHasher::new(AUDIT_LAW_KIND, semantics_id).str(self.name());
        e = e.u64(self.clauses().len() as u64);
        for c in self.clauses() {
            e = match c {
                Clause::Evidence { metric } => e.u32(0).str(metric),
                Clause::Expect {
                    metric,
                    value,
                    tolerance,
                } => e.u32(1).str(metric).f64(*value).f64(*tolerance),
                Clause::Range { key, values } => {
                    let mut e = e.u32(2).str(key).u64(values.len() as u64);
                    for v in values {
                        e = e.str(v);
                    }
                    e
                }
                Clause::Includes { key, values } => {
                    let mut e = e.u32(3).str(key).u64(values.len() as u64);
                    for v in values {
                        e = e.str(v);
                    }
                    e
                }
            };
        }
        // x-input / x-metric / x-at-least are declarations, not a sequence: their order in the
        // file cannot change a measurement, so they are hashed sorted by name (the clauses
        // above keep their order, which decides the verdict)
        let mut inputs: Vec<_> = self.inputs().iter().collect();
        inputs.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, ty) in inputs {
            e = e.u32(3).str(name).str(&ty.canonical());
        }
        let mut metrics: Vec<_> = self.metrics().iter().collect();
        metrics.sort_by(|a, b| a.0.cmp(&b.0));
        for (name, expr) in metrics {
            e = e.u32(4).str(name).str(&expr.canonical());
        }
        let mut floors: Vec<_> = self.at_least().iter().collect();
        floors.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        for (name, n) in floors {
            e = e.u32(5).str(name).f64(*n);
        }
        // x-series: written only when the law declares one, so every other law keeps its
        // identifier; the series semantics is in it because the series quantity is
        // computed by this crate
        if !self.series().is_empty() {
            e = e
                .u32(6)
                .bytes(&crate::law_input::AUDIT_SERIES_SEMANTICS_ID)
                .u64(self.series().len() as u64);
            let mut series: Vec<_> = self.series().iter().collect();
            series.sort_by(|a, b| a.0.cmp(&b.0));
            for (name, expr) in series {
                e = e.u32(7).str(name).str(&expr.canonical());
            }
        }
        e.finish()
    }
}
