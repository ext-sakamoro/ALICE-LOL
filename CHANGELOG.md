# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- 比率の Law の数の出所: `ProportionLaw::from_file_with_source(text, source, laws)` が数の literal ごとに (source, 行, byte 列) を記録する (`LiteralId` / `Literal` / `LiteralRole`、役は default / range / 式 / require の 4 つ) `literals()` は Law に効く literal を位置の順に、`shadowed()` は派生の Law が上書きした literal (restate した param の default と range、param にした let の定数) を上書きした行と共に返す `BoundProportion::feeding(name)` は値 `name` に効く literal を、読む名前をたどって (let の連鎖、param の default) 推移的に返し、bind が値を与えた param の default は含めない (`bound_defaults()` が別に返す) range は bind が範囲外を拒否する (丸めない) ので効かない、require の定数は値を拒否するだけで効かない 数は今までと同じに読み、Law の等価と識別子は出所を含まない (`from_file_with` は source が空) `LawExpr::number_tokens` は式の文字列の数の token を (byte 位置, 値) で返す (符号は演算子で literal に含めない、名前の中の数字は literal でない) 試験 `tests/proportion_literal_provenance.rs` は手で数えた行と列の表と比べる (列のずれ、token の欠落、派生の上書き漏れ、bind の無視、1 段で止まる追跡、require の役の取り違えの変異で red)
- 比率の Law (`kind proportion`) の行の頭語の表 `proportion_law::LINE_WORDS` (law / kind / derive / claim / source / group / param / let / out / point / require): 読み手は、頭語が表に無い行を、行を読む前に `unknown line` で拒否する 法則の文を読む側 (法則が持つ数の検査など) が、law の行かどうかをこの表だけで判定できる 試験 `every_line_word_reads_and_no_other_word_does` は、module doc から書いた行の fixture と表が同じ語の集合で、どの fixture も読め、表に無い語は拒否されることを見る (表から語を落とす / 足す変異で red) 試験 `the_line_table_is_the_words_the_parser_dispatches_on` は読み手の source から振り分けの語 (`word` と比べる文字列、`kind` 行、`match word` の文字列の腕) を数え、表と同じ集合であることを見る (表に無い腕を足す変異、読む前の拒否を外して腕を足す変異で red)
- 場面のめくりの Law `laws/scene/page_turn.law` を `kind sequence` で書いて同梱 (`BUNDLED_SEQUENCE_LAWS` に `page_turn`): ページ末尾のコマが結果を保留している 5 条件 (反応の無い接触 / 接触前の踏み込み / 踏み込み前の構え / 読者だけが知る事実 / 動作の無い端までの距離) を、各コマの `page_break_after` (boolean) と 1 要素の範囲 `next` で読み、直後の 1 コマで払われなければ group `page_turn` が soft 1 件 答えの表 `alice-lol/tests/data/scene_law_answers.txt` に 20 のページ境界の行 (直後に払われない 2 件) を手で書き、Rust と Python が byte 一致で通す 識別子は `tests/data/rule_law_ids_v2.txt` に記録
- 列の Law `kind sequence` に 1 要素の範囲 `next <u>` (conformance/TASK.md「Sequence」の式の表): `any <v> next <u>: <body>` / `all <v> next <u>: <body>` は `<u>` の直後の 1 要素だけを範囲にする (`<u>` が末尾なら空、空の範囲は any が偽で all が真、`<u>` 自身を含まない、2 つ後は入れ子) 予約語に `next` を足す 両方の読み手 (Rust と `scripts/law_rules.py`) が同じ表 `tests/data/sequence_law_cases.txt` / `sequence_law_answers.txt` の受理 / 拒否 / 答えの行を通す 意味論の pin `SEQUENCE_SEMANTICS_PINS` の探針に `next` の規則と要求を足したので測り直した値と `SEQUENCE_SEMANTICS_ID` が動き、列の Law の識別子 (`tests/data/rule_law_ids_v2.txt`) も動く (`kind sequence` は 0.4.2 の後に入ったので id の移動は版の区切りを要しない)
- 場面のコマ列の Law 3 本を `kind sequence` で書いて同梱 (`laws/scene/ellipsis_recovery.law` = 省略の復元 7 文を causality / tension / continuity の 3 group に、`show_tell_split.law` = 絵と言葉の分担 1 文、`tension_absence.law` = 危うさの不在 1 文を `first` で) `rule_law::BUNDLED_SEQUENCE_LAWS` / `bundled_sequence_law(name)` で読む (利用側は写しを持たない) 試験 `tests/sequence_law_oracle.rs` は同梱の text が file と byte 一致し、読め、`laws/scene/` の全 file が同梱されていることを見る (0 件は fail) `examples/law_id_demo.rs` が sequence の pin と測り直した指紋、同梱 3 本の識別子を出す 識別子は `tests/data/rule_law_ids_v2.txt` に記録
- 列の Law `kind sequence` の評価器と識別子 (conformance/TASK.md「Sequence」の「The answer」): `RuleLaw::Sequence` / `RuleKind::Sequence` として `rule_law_from_file` が読み、`respond` が要素ごとに規則を評価して `{"compared": <n>, "violations": ["<index> <name> <strength>"...], "undecided": null}` を返す (入力の型違いと `min` 未満は `undecided`、拒否は無い、鍵の欠落は要求の誤り) `after` / `before` / `except` は要素自身を含まず、空の範囲は `any` が偽で `all` が真、`group` は要素ごとに最も強い違反 1 件、`first` は最初の要素だけ 意味論の pin `SEQUENCE_SEMANTICS_PINS` / `SEQUENCE_SEMANTICS_ID` (探針の Law 1 本と要求 11 件の答えの digest、`sequence_semantics_fingerprints` が測り直す)、識別子は kind tag `lol.law.sequence/v1` の下に入力・`over`・規則・group を畳む 手で書いた答えの表 `alice-lol/tests/data/sequence_law_answers.txt` (19 件) を Rust と Python (`scripts/law_rules.py` の `_sequence_answer` / `_sequence_vectors` / `coverage`) の両方が byte 一致で通す 見本の Law `laws/spike/story_beats.law` を corpus に加え、識別子を `tests/data/rule_law_ids_v2.txt` に記録 (`scripts/rule_law_ids.py` に `sequence` の semantics 行)
- 列の Law `kind sequence` の読み手 (conformance/TASK.md「Sequence」): 順序のある list の要素ごとに規則を評価する Law の kind 入力は量の Law の `x-input` の型 (`list of` / `record` / `optional`) で読み、`over <input> as <変数> [min <n>]` が列を指名する `rule <label> <hard|soft> [first]: <式>` の式は順序つきの量化 `any` / `all` × `after` / `before` / `except` / `in`、field の path、`present` / `absent` / `has` / `empty`、`==` / `!=`、`and` / `or` / `not` / `implies` `group <name>: <label>...` は要素ごとに最も強い違反 1 件に畳む 空の範囲は `any` が偽で `all` が真、範囲は `<u>` 自身を含まない `rule_law::sequence_law_from_file` (型付け、256 token / 64 段の限界、example の形) 受理 12 / 拒否 50 の表 `alice-lol/tests/data/sequence_law_cases.txt` を Rust (`tests/sequence_law_oracle.rs`) と Python (`scripts/law_rules.py` `read_sequence_law`、`scripts/test_law_rules.py` `Sequence`) の両方の読み手が読む 答えの評価器と識別子は次の変更で足す
- `x-input` の型に `boolean` (JSON の `true` / `false`、`null` / `0` / `1` / `"true"` は合わない) を足した (conformance/TASK.md「Types of x-input」、`law_input::InputType::Boolean`、`scripts/law_schema.py`、`conformance/ref_impl.py`) 欠けている (absent) / `null` / `false` の 3 つを区別する試験を両方の読み手に置いた 列の Law では `boolean` の field は boolean の式として読む
- 規則の Law の整数と時刻の算術 (conformance/TASK.md「Predicate」): `+` / `-` を整数どうし、時刻 ± 整数 (時刻)、整数 + 時刻 (時刻)、時刻 - 時刻 (整数) に定義した `half(n)` は `n / 2` を負の無限大の向きに丸める (`half(-7)` は -4) 結果が -(2^53 - 1) から 2^53 - 1 (整数と時刻の範囲) を外れると要求を拒否する (折り返さず、端に寄せない) `time + time` / `integer - time` / 金額と整数・時刻の `+` `-` は読めない 使えるのは predicate / table / memory で、machine と procedure の式には無い 試験 `tests/rule_law_oracle.rs` (`integer_range_both_ends` / `time_range_both_ends` / `half_rounds_toward_minus_infinity` / `midpoint_of_an_odd_span` ほか) と `scripts/test_law_rules.py` の `Arithmetic`
- 意味論の識別子を、Law が使う機能から組み立てる `rule_law::composed_semantics(kind, money, arithmetic)`: 式の意味論 (`RULE_SEMANTICS_ID`) に、金額、算術の順で各機能の pin を畳み、表・procedure・memory・契約は種類の pin を最後に畳む 算術を使わない Law は今までの定数と同じ値になり (`MONEY_SEMANTICS_ID` などを含む 9 通りを試験で照合)、識別子は動かない 算術を使う Law は `ARITHMETIC_SEMANTICS_PINS` を含む識別子で読み、版の `semantics` 行もその値を書く `RuleLaw::semantics_id()` を公開した
- 算術の意味論の pin を、両方の読み手が同じ値を測れる形で定義した (conformance/TASK.md「The measured arithmetic semantics」): 決まった predicate の Law と 17 件の要求 (どの演算も結果がちょうど ±(2^53 - 1) で成り立つ要求と、演算と側ごとに範囲を 1 だけ出て拒まれる要求を含む)、答えはプログラム契約の 1 行の形 (区切りと文字の書き方を固定、拒否は理由を除いて `{"rejected": ""}`) の SHA-256 `rule_law::{ARITHMETIC_PROBE_LAW, ARITHMETIC_PROBE_REQUESTS, wire_line}` と、例から移した `law_input::{json_text, write_json}` を公開した `scripts/rule_law_ids.py --check` は参照実装で測った値と記録した pin を照合し、pin が未記録 (全 0) なら fail する
- 同梱の動きの Law を読む口: `motion_law::BUNDLED_MOTION_LAWS` (`(名前, 本文)` の一覧) と `motion_law::bundled_motion_law(name)` 描画側は写しを持たずにここから読む `examples/motion_check.rs` は law file の代わりに `bundled:<名前>` を受ける 試験 `tests/motion_law_bundled_oracle.rs` は `alice-lol/laws/motion/` の全 `.law` が同じ byte で export され、読めて、file 名が law 名で、識別子が記録どおりであることを見る (file が 0 件なら fail)
- 動きの Law に色と光の channel を足した: `hue` (回転数、1 で一周、`[0, 1)` に折り返す)、`saturation`、`lightness`、`glow` (いずれも `[0, 1]` に clamp) 色は HSL で、既定 (`lightness` 1) は色相によらず白なので、色の channel を書かない Law は今までどおり白で描かれる `glow` は形のすぐ外 (1/8 em) に Law の色で出る光の輪 `MotionLaw::sets_colour` と `MotionLaw::law_id_under` を公開した
- `motion_frame` の参照 frame を 1 pixel 4 byte (赤・緑・青・alpha、premultiplied) にした glyph は読む順に重ね、後の glyph が上 (`out = glyph + out * (1 - a)`) `hsl_to_rgb`、`GLOW_RADIUS_EM`、`CHANNELS_PER_PIXEL` を公開した `frame_luminance` は赤・緑・青を `2126 : 7152 : 722` (Rec. 709) で重み付けした平均 (灰色の pixel は従来と同じ値) 試験は 10 件 (色・光の輪・重ね順・輝度の重み) で、native / wasm32-wasip1 / iOS simulator の 3 つで同じ hash を確かめる
- `PREVIOUS_MOTION_SEMANTICS_IDS`: 色の channel を足す前の動きの意味 `dfcf2c6c` は、今の pin の最初の 2 つが同じ値を測るので再現する その意味で書かれた参照 (`LawRef`) は、色の channel を使わない Law に限って今も解決する (Law の識別子はその意味の下で計算し直す) 試験 `a_reference_under_the_semantics_before_colour_still_resolves`
- **Breaking:** `MOTION_SEMANTICS_ID` が dfcf2c6c から 2645e28f に変わる (色の pin を足したため、dfcf2c6c は `PREVIOUS_MOTION_SEMANTICS_IDS` に残す) 動きの Law の識別子もすべて変わる (例 `laws/motion/heartbeat.law` は f8fbe018 から 3d34f21e)
- **Breaking:** `FRAME_SEMANTICS_ID` が 111edba2 から 13a9146e に変わる (frame が 1 pixel 4 byte になり、旧 frame は描き直せないので以前の一覧には入れない) 心拍の参照 frame の hash も変わる (a268690d から 7537574e ほか)
- `stdlib::hardsurface::skadis_sdf::SkadisPanelSpec` と `try_skadis_panel(&spec, wall_min_mm)`: SKADIS の板を spec から作る field は格子 `SkadisGrid` (`Centred` = 板の中心に揃える、300 で 85 穴 / `CornerV10` = 角から揃える、300 で 98 穴)、抜き穴 `SkadisCutouts` (`None` / `V10` = peg の無い 20 mm の cell に 28 × 18 mm R4、mount から 25 mm 以内と外周 12 mm の frame に掛かるものは除く)、数の field は一辺・板厚・角の丸み・縁から最初の穴まで (`edge_margin`、IKEA 非公表、既定 20)・peg 穴の clearance (`peg_clearance_mm`、nominal 0、V10 は FDM の 0.3) `SkadisPanelSpec::classic(size, thickness, r)` は `skadis_panel(...)` の文と同じ板 (出力の node は byte 一致、golden 4 件)、`SkadisPanelSpec::v10(size)` は V10 (印刷の pipeline の generate.py と出典付きの SKADIS_SPEC.md: stadium 5.3 × 15.3、角 R9、丸い Ø5 の mount) spec の数の field は `SkadisPanelSpec::validate` が検査する (有限で範囲内、数でない値は Law の `min` に捨てられ肉の計算をすり抜けるので計算の前に拒む) 例 `examples/skadis_v10_panel.rs` builder は全ての穴の 2D の形 (角丸の長方形・円・stadium) から最も薄い肉を厳密に出し (`SkadisPanelSpec::min_wall_mm`、V10 300 で 2.0 mm = 斜めに隣り合う抜き穴の間)、`wall_min_mm` 未満なら作らない 試験 `tests/skadis_panel_spec.rs`: generate.py の位置で穴が全部開く (peg 98 / 抜き穴 / connector 32 / mount 6)、抜き穴は generate.py が置く cell にだけ、peg 穴の形と角 R9、SDF を標本して測った最も薄い肉が builder の値と 0.05 mm 以内 (release)、下限を満たせない spec は Err で node を作らない、keepout だけが効く余白 22 の spec、変異 7 (格子・keepout・frame の除外・clearance・角の丸み・肉の計算・抜き穴の丸み) で red
- `limits::SpecError::Geometry(GeometryError { kind, limit_mm, measured_mm })`: spec の値は範囲内でも、作った形から測った量 (呼び出し側が与えた値でなく builder が測った値、例: 最も薄い肉) が下限に届かない時の error (`FloatLimit` は与えた値が範囲を外れた時)
- `stdlib::hardsurface::skadis_sdf::skadis_connector_2x2_sdf` / `skadis_connector_4x4_sdf`: SKADIS の板どうしを繋ぐ connector (V10) 2x2 は 50 × 24 mm・縦の辺 R2・穴 4 つ (X ±20、Z ±6、Ø2.7)・中央の溝 25 × 1.5 mm R0.5、4x4 は 24 × 24 mm から 4 隅に R2 の円を引いた形 (幅 20 の十字の凹角を R2 で埋めた形と同じ)・穴 4 つ (±6) 座標は板と同じ (面は X-Z、厚みは Y) 試験 `tests/skadis_connectors.rs`: 面積を閉形式と比べる (2x2 1136.38 mm²、4x4 540.53 mm²) と穴・溝・角の点の内外、変異 3 (溝の幅を半分、4x4 の角の円を 0、2x2 の丸みを 0) で red
- `alice_lol_ui::frame` に 9 つ目の検査 `text-cover` (文字の札が対象を覆わない) を足した: 札 (role `readout` / `hint`、DOM でも canvas の probe でも) が `subject` の矩形と端の許容 (0.5 CSS px) の 2 乗より大きく重なると `TextCoversSubject` 包含も違反 (札の箱が小さい対象を丸ごと含むと対象は見えない) `trajectory` は対象に数えない (経路の線分の脇の札が触れるので、覆う割合を見る `control-cover` に任せる) 比べた数 = 札 × 対象の組、0 なら compared nothing 既存の利用者は検査を列挙しているので、`checks` に `text-cover` を足した時だけ走る 併せて frame の collector (`js/collect.mjs`) は canvas の probe の項目に文字の箱 `text: { scroll_w, client_w, scroll_h, client_h }` (描いた文字の広がりと収めるはずの箱、CSS px) を渡す (これまで probe の項目は常に `text: null`) ので、canvas だけに文字を描く画面も `text` 検査 (はみ出しと重なり) で DOM の文字と同じに比べられる 箱の辺が欠けた時は数でない値として残し、検査の command は report を読めないとして止める (箱の無い札として通さない) 試験: `js/test/fixtures/canvas-text.html` (文字を描く canvas と probe) で collector の 2 本 (`MIN_TESTS` 9)、`src/frame.rs` の 5 本、`tests/frame_cli.rs` の 1 本 (`scripts/ui_frame_tests.sh` の下限 lib 31 / command 6)
- `stdlib::hardsurface::pattern_sdf::try_esp32_enclosure` と `Esp32EnclosureSpec::validate`: USB の開口が壁の面に収まらない spec を `SpecError::FloatLimit` (`kind = "usb_opening_width"`) で拒む (`esp32_enclosure` の fallible 版、LOL の構文はこちらを通る)
- CI: 他の crate の `PREVIOUS_*_SEMANTICS_IDS` は一覧全体としてだけ使える (`contains` / `len` / `is_empty`、全体を回す iterator や for、引数として丸ごと渡す) とし、添字・slice のパターン・`.first` / `next` / `take` などを拒む `scripts/upstream_previous_ids_check.py` と試験を足した (ALICE-Edge と同じ中身の共有 file) 上流は major で一覧を空にする 走査した .rs が 0 件なら失敗 (ci.yml と preflight)
- CI: `UI frame collector` workflow が frame の collector (`alice-lol-ui/js/collect.mjs`) を headless Chromium の実際の page で試験する (`alice-lol-ui/js/test/collect.test.mjs`、fixture `fixtures/frame.html`): overflow の祖先に切られた要素の矩形 / scroll する container の中の操作部品の hit 矩形 / role の無い pointer を取る要素 / overlay の中の部品と overlay の上の knob の標本 / 文字の大きさ (font size、transform の縮尺、data-ui-text-px、報告の無い data-ui-text、自分の下限と理由) / 文の中の link / pointer と画面幅 これまで collector は手動の通しでしか確かめておらず、退行しても CI は red にならなかった collector の変異 4 種 (scroll container の除外・transform の縮尺・overlay の所属・pointer を取る判定) がそれぞれ 1 件 red、通った件数が 7 未満なら fail path filter (`alice-lol-ui/js/**`) の時だけ走る
- `alice_lol_ui::frame` の `text-size` が描かれなかった文字を数えずに通さないようにした: 文字を描くと宣言した要素 (`data-ui-text` か `ui-frame.json` の `text_elements` の selector、例 SDF の文字 canvas) が大きさを報告しない時は `TextNotReported` (skip でなく違反) / 何行描くか (`data-ui-text-lines`) を報告した要素は箱の高さが 行数 x 文字の大きさ 以上でないと `TextSquashed` (browser が描画を縦に潰している) `run` は `launch` {channel, args} で browser を起動し (GPU の無い環境で WebGL の canvas を描くための software GL)、`scroll_through` で収集の前に page を下まで送って戻す (画面に入った時に描く canvas のため) 収集の前に、文字を描くと宣言した見えている要素 (自分の文字を持たないもの) がすべて大きさを報告するまで最大 `text_wait_ms` (既定 30000) 待つ (描くのに時間がかかる canvas のため、時間切れの残りは TextNotReported) 試験 lib 26
- CI と preflight: 共有の `scripts/lock_sources_check.py` と試験 (ALICE-Edge と同じ bytes) を持つ 追跡している全ての Cargo.lock が alice-* を git から取り、lock の間で同じ source を引くかを見る (fuzz / tools の lock だけが古い commit に残るのを止める、lock が 1 本も読めなければ失敗)
- `alice_lol_ui::frame` に 8 つ目の検査 `text-size` (描画された文字の大きさの下限) を足した 既定 12 CSS px、page が画面より広く組まれて縮めて表示される時は `screen_w / 幅` を掛けた画面上の大きさで比べる 注記など小さい文字を意図する要素は自分の下限 (`text_min_px`) を理由 (`text_min_reason`) と一緒に書き、理由の無い下限は `TextMinWithoutReason` を報告して既定の下限で比べる 閾値は `ui-frame.json` の `min_text_px` collector は自分の文字 (text node) を持つ見えている要素すべてについて font size に transform の縮尺を掛けた値を記録し (role の無い要素は `text` item、画面外の検査は読まない)、canvas / SDF の文字は page が `data-ui-text-px` で、probe は `text_px` で報告する 下限は `data-ui-text-min` / `data-ui-text-reason` 併せて、scroll する container (overflow auto / scroll) の中で一部だけ見えている操作部品は、触れる大きさを見えている帯でなく部品全体で測る (scroll すれば届く) 試験 lib 24
- `alice_lol_ui::frame` を縦に流れる web の画面に合わせた (2 つ目の利用者で実測): 画面外の検査は、page が縦に流れる時は横の収まりと、固定 (fixed / sticky) の要素の縦の収まりだけを見る (下の方の内容は scroll で届く、流れない画面は今までどおり全部) `Viewport::scrolls_y` と `FrameItem::pinned` / page が画面より広く組まれている (browser が縮めて表示する) ことを `PageWiderThanScreen` で報告する (`Viewport::screen_w`) / 文の中の link は触れる大きさの検査から外す (WCAG 2.2 SC 2.5.8 の inline の例外、`FrameItem::inline_text`) collector がこれらを記録する 試験 lib 19
- `alice_lol_ui::frame` (`FrameLaw` / `FrameReport` / `FrameVerdict` / `FrameViolation`): 描画された 1 画面の検査 (`UiLaw` は部品の宣言した大きさ、こちらは今の画面) 7 つの検査 = 重なり順 (overlay の中で他の要素が上に出ていないか、overlay 内の点を `elementFromPoint` で採る) / 触れる大きさ (phone は `UiLaw` の 44 / 48 px、mouse は WCAG 2.2 SC 2.5.8 の 24 px、phone か desktop かは pointer が coarse か、無ければ画面の短辺で決める) / overlay の外の操作部品が対象 (`subject` / `trajectory`) を覆う割合 (既定 10 %、sheet は場面を覆うためのものなのでその中の button は数えない) / 操作部品どうしの重なり / 文字のはみ出しと文字どうしの重なり / 画面外 / 上部の帯 (`chrome`) が画面に占める割合 (既定 phone 12 %、desktop 8 %) 比べた件数が 0 の検査は fail、project が走らせる検査と閾値は `ui-frame.json` で決める 既定の 10 % は web game の傾き knob の実測 (desktop 4.5 % は問題なし、phone 16 % / 24 % は部品を隠すと報告された) から
- `alice-ui-frame-check` (feature `serde`): frame report (JSON) を検査する command (`--config` / `--json`、違反 1 / 読めない 2) `run` で `js/collect.mjs` と `js/run.mjs` (binary に同梱) を node で走らせ、project の viewport ごと・scenario ごとに画面を測って検査し、違反した要素を枠で囲んだ screenshot を書く canvas が描いたものは page の `window.__uiProbe()` から読む
- CI: `scripts/ui_frame_tests.sh` が `alice-lol-ui` の frame の試験を feature `serde` で走らせ (lib 16、実際の画面から測った report への command 5)、走った件数が足りない時は fail する (既定の `cargo test` は `serde` なしなので、この 2 つは走らない)
- 世界の Law の材質に `contact_angle` (水の静的接触角、度、0 より大きく 180 以下、`basis measured|assumed`) を足した 粒が面に留まる時の形を決める値 `laws/world/mochi_in_the_rain.law` の `mochi` に 60 (assumed、根拠と 40-90 の幅を source に) を書いた 試験 `a_contact_angle_is_stated_with_its_basis_and_range` (結合と basis、幅の両端、0・負・180 超の拒否、書かない Law の識別子は変わらない)
- **Breaking:** `mochi_in_the_rain` の識別子が 682b0a5e から 9446884f に変わる (`contact_angle` を書いたため)
- 世界の Law: 材質の動的弾性率の表 `material <m> dynamic shear|youngs at <f Hz> storage <expr> loss <expr>` (周波数ごとに 1 行、1 材質に 1 種類、`material <m> dynamic basis measured|assumed`) を足した `DynamicModulus::at` は表の周波数では行の値そのもの、間は両対数軸で線形補間 (損失 0 の端は線形)、範囲外と 0 以下・非有限の周波数は答えない (外挿しない、緩和 model は当てはめない) 例の餅は測定条件ごとに別の材質にした: `mochi_48h_30c` (Isono ら 1990 Fig. 4、48 h 冷蔵、30 °C、0.1 Hz のせん断 G' 4.27e5 / G'' 1.00e4 Pa、測定)、`mochi_5d_19c` / `mochi_5d_30c` (Horiuchi 1995 Fig. 1、5 日冷蔵、19.2 / 30.2 °C、3-100 Hz の E' / E''、図から ±0.02 decade で読んだ値、測定) 場面が使う `mochi` は 5 日 30 °C の表を 48 h の水準に合わせた仮定 (係数 E(48 h) / E'(5 d, 3 Hz) ≈ 0.117 を Law に書き、basis assumed) で、2 つの測定を 1 本の曲線には繋がない `mochi` から布の parameter (stretch_compliance / bend_compliance / damping) と param softness を外した (餅は布ではない) 例 `world_check` は `dynamic <m>:` の機械向けの行を出す 意味論の pin と餅の law id が変わった (world 意味論 id 6a60d2d0… → 5a1f3dda…、餅の law id 36f7ec88… → 682b0a5e…)
- 世界の Law: 手で持つ時の値 `material <m> adhesion` (N、手の保持が外れる引っ張り) と `material <m> contact_area` (m^2) を足し、どちらも `basis measured|assumed` を書ける 手の皮膚を `hand_youngs_modulus` (Pa) と `hand_poisson_ratio` で書く (両方か無し、basis を書ける) 保持の硬さは Law に書かず `BoundWorld::grip` が導く: 弾性半空間上の円形平坦接触 (Boussinesq) の `k = 2 a E / (1 - ν^2)`、`a = sqrt(A / π)` を材料と皮膚で直列にする 接触半径が物体の厚さよりずっと小さい間だけ成り立つ (半空間の近似) `describe` は adhesion・接触面積・導いた硬さと手の値を出す 例の餅は adhesion 2 N と接触面積 2 cm^2 を仮定、皮膚は 310 kPa (指の皮膚の押し込み試験の報告値、方法で 40-300 kPa に散るので仮定) と ν 0.48 を仮定 皮膚の値の報告の幅を `hand_youngs_modulus spread <lo> <hi>` で書け、`describe` は幅の両端での保持の硬さも出す (餅は 40-310 kPa で 8.04e2..5.18e3 N/m) 例 `world_check` は機械向けに `hand_skin:` と `grip <m>:` の行 (SI 単位の値と硬さの bits) を出す 意味論の pin と餅の law id が変わった (world の意味論 id 52fce0e0… → 6a60d2d0…、餅の law id 02a85cd0… → 36f7ec88…、以前の id は同じ bit を出さないので以前の世代としては認めない) 試験 `world_law_oracle` の 5 本 (閉形式、面積 4 倍で硬さが厳密に 2 倍、要る値が欠けると導かない、手の行の拒否と範囲、幅の行の位置と範囲)
- 世界の Law (`kind world`、`alice_lol::world_law`): 材質 (密度・摩擦・反発・柔らかさ) と雨 (有無・強さ mm/h) を `alice-physics` の parameter の名前と単位で書く 範囲外の値は丸めず行番号つきで拒否する `BoundWorld::describe` は値から計算した平易な文を返し、語の閾値を持たない 反発の文は `physics` feature の試験で実際の落下と照合する `physics` feature で `PhysicsMaterial` / `RigidBody` / `ClothConfig` / `DeformableConfig` に渡し、雨は質量流束から `ParticleEmitter` の `emission_rate` または `SphConfig` の粒子質量での粒子数にする 例 `laws/world/mochi_in_the_rain.law`、弾性は `shear_modulus` (Pa) と `poisson_ratio` を任意で書き、それぞれ `basis measured|assumed` で出所を明示する ヤング率は書かず 2G(1+ν) で導く 例の餅の G は文献 (Isono ら 1990、30 °C、0.1 Hz) の図から読んだ値、ν は仮定 確認 `world_check`、文法 `lol.gbnf`、fuzz `fuzz_world_law_read`
- CI: `scripts/law_tests.sh` に `llm-bridge` の組を足した 文法の試験 `lol_gbnf_test` は世界の Law の field 名を確かめるので法則の試験の一覧に入り、`llm-bridge` の matrix の log で 1 件以上走ったかを `law_tests_from_log.py llm-bridge` が見る `world_law_physics` は `physics` の組に移した
- CI: `scripts/frame_targets.sh` が世界の Law を wasm32-wasip1 で `physics` feature つきで build し、oracle 2 file を wasmtime で実行する 合格数が足りない時は fail する
- CI: `scripts/grid_teeth_check.sh --anchors-only` (試験 `scripts/test_grid_teeth_check.py`) が 5 つの変異すべてを build なしでファイルの複製に当てて確かめ、push ごとに `grid-teeth-check.yml` の `changes` job と preflight で走る 変異の anchor を動かした commit が週次でなくその commit の CI で red になる 変異が当たらない / 変異したコードが compile できない場合は、その変異を飛ばさず表に載せて red にする (他の変異は最後まで走る) RED は test の FAILED 行・stack overflow・signal がある時だけ数える (exit status だけでは、名前が変わった test target も RED と読んでいた) 変異なしで既に red の target はどの変異も捕まえたことにしない
- CI: `scripts/workflow_pipefail.py` (試験 `scripts/test_workflow_pipefail.py`、他の repo と同じ中身) が、pipe する `run` step が pipefail で走るかを全 workflow で確かめる coverage、ALICE-Law の block、週次の Summary の step を `shell: bash` にした
- `alice_lol::json_lite` を公開した (JSON の厳密な部分集合の reader: escape なし / 重複 key は拒否 / 有限の数 / 入れ子は 16 段まで) 他の crate が同じ reader で入力を読めるようにするため
- proportion law の `group <name>: <param> …` 行: 同じ名前の行が順序を問わない組 (member は param の並び) を作り、law の識別子に入る (group の無い law の識別子は変わらない) 知らない param・2 つの member に出る param・長さの違う member・空の member・名前でない group 名は拒否する (例 `proportion_check` が表示する)
- `alice_lol::rng`: seed から決まる乱数列 (xorshift64\*) を `alice-lol-datagen` から移した (datagen は再公開する)
- proportion law の文法 `derive <law> <file>` と `require <expr> <= <expr>`: `derive` は他の law の param・let・require・出力を引き継ぎ、param の既定値と範囲を言い直す / 名前を読まない let を param にする / param・let・require・出力を足す (引き継いだ let・出力の再定義、名前を読む let の param 化、自分自身からの derive は拒否する、派生した law は元の law の出力をすべて持つ) 元の law は呼び手が読んで `ProportionLaw::from_file_with` に渡す (`ProportionLaw::derives_from` が derive 行の law と file を返す、library は file を読まない) `require` は param と let の間の上限を述べ、`bind` は成り立たない値を破った行と両辺の値つきで拒否する (`SampleError::Refused`) law の識別子は require と元の law の識別子を含む (どちらも無い law の識別子は変わらない) 例 `proportion_check` は derive した law を読み、元の law と require と `group` 行を表示する 試験: 文法 (引き継ぎ・言い直し・昇格・追加、拒否 11 通りを理由の文で、識別子)、派生した law は元の出力をすべて持つ
- 比率の Law (`kind proportion`、`alice_lol::proportion_law`): 名前付きの param (既定値と範囲) と `let` から、名前付きの出力 (`out` = scalar、`point` = 3 つの数) を計算する 何を測るかは知らず、読む側が名前で取る (`BoundProportion::scalar` / `point` / `outputs`) 式は research の Law と同じ評価器 (FMA なし、関数は alice-det-math)、出力は `f64` のままなので、同じ law と値は全端末で同じ bit になる 識別子は種類の tag `lol.law.proportion/v1` と振る舞いから計測した `PROPORTION_SEMANTICS_ID` で作る (`scripts/id_move.toml` に追加) 法則への参照は `LawRef::proportion` / `LawRef::resolve_proportion` 例 `examples/proportion_check.rs`
- 記憶の規則の Law `kind memory` (conformance/TASK.md「Memory (`kind memory`)」): 登場人物の記憶 1 つを `category <name>` / `formed <integer>` (形成の順) / `weight <axis> <weight>` (軸ごとの符号付き整数、絶対値 2147483647 まで、`-0` は不可) / `link <law id>` (拠り所の記憶) / `x-input` / `const` / `recall when <式>` (高々 1 行) / `line <label>: <text>` (言う台詞) の行で書く 要求は `x-input` の値で、答えは `{"recalled": <recall の式の値、無ければ false>}` 識別子 (kind `lol.law.memory/v1`、`MEMORY_SEMANTICS_ID`) は category・formed・weight (軸名の順)・link (識別子の順)・入力・定数・recall の式を覆い、`line` の行は覆わない (台詞を書き換えても同じ記憶) Rust の reader `rule_law::MemoryLaw` (`category` / `formed` / `weights` / `weight` / `links` / `lines`)、`MEMORY_LAW_KIND` / `MAX_WEIGHT` / `MEMORY_SEMANTICS_PINS` / `memory_semantics_fingerprints`、独立実装 `scripts/law_rules.py` に同じ kind、fixture `laws/spike/demo_memory.law` (識別子は `scripts/rule_law_ids.py` が `alice-lol/tests/data/rule_law_ids_v2.txt` に書く)、試験 `alice-lol/tests/memory_law_oracle.rs` (10 件、識別子を動かす field ごとに 1 件の変異を含む)、`MEMORY_SEMANTICS_ID` を `scripts/id_move.toml` に登録 delta の key に `weight <axis>` / `link <id>` / `line <label>` を足した `examples/law_id_demo.rs` に記憶の Law の節を足した
- ALICE-Law G11 を pass にした: `conformance/g11.toml` を ALICE-Law の `scripts/g11_table_gen.py` で `conformance/g11-shared-rows.toml` と `conformance/g11-own.toml` (この crate の checker の行、G2 の `scripts/g2_sites.py` と G10 / G13 の `scripts/clippy_lib_gate.py` の gate ごとの canary を含む) から生成し (22 行、`scripts/g11_table.sh` で指摘 0)、自前の行の canary はどれも checker の変異で red になることを測った 共有 file の表 (`.github/shared-files-pin`) と G11 の表 (`.github/g11-table-pin`) を ALICE-Law 0a5de013 にし、表がこの crate に並べる pending の 23 行を目標の bytes にした (`.github/actions/alice-siblings`、`scripts/alice_siblings_check.py`・`changed_paths.py`・`fneg_fma_ir_check.py`・`id_move_check.py`・`semver_gate.py`・`workflow_concurrency.py`・`law_readme_block_check.py` と各試験、新しく `scripts/release_baseline.py` と `scripts/check_pipe_grep_q.py` とその試験) `check_pipe_grep_q` と `test_release_baseline` を CI と preflight に配線し、`grep -q` で終わる pipe 5 箇所 (`scripts/registry_consumer.sh`、`scripts/preflight.sh`) を `grep … >/dev/null` に直した `.github/workflows/g3-ir.yml` に `changed_paths.py gate` の job を足した clippy job は識別子の検査の前に、比べる release (最新の `alice-lol-v*` tag) の manifest が path で引く隣の repo (0.4.2 は ALICE-SDF / Zip / LLM / Physics / Kinematics) のうち無いものを clone する (`scripts/id_move_check.py` はその tree が pin した commit を取り寄せて比べる) `scripts/history_free_tests.py` に、試験が自分で作った一時の repository の履歴を読む行を path と行の文字列で除外する `EXEMPT` を足した (行が無くなった除外は fail)
- 規則の Law の file の上限 (conformance/TASK.md「Limits of a rule law file」): file の大きさ 4 MiB (UTF-8 の byte)、読まれる行 100000、1 つの式の token 256、式の入れ子 64 (括弧・`not`・関数呼び出しが 1 段)、数字 40 文字 (符号を含む、-2^127 が 40 文字、`example` 行の JSON の数も)、`example` 行の JSON の入れ子 512 (要求と同じ) 値は 1 つの表 `conformance/rule-limits.toml` にあり、`scripts/law_rules.py` はそれを読み、`rule_law::MAX_LAW_BYTES` / `MAX_LAW_LINES` / `MAX_EXPRESSION_TOKENS` / `MAX_EXPRESSION_DEPTH` / `MAX_NUMERAL_CHARS` / `MAX_JSON_DEPTH` は同じ値 (`tests/rule_law_limits.rs` が表と照合、TASK.md の表も試験が照合) 上限を超える file は確保の前に読まない (Rust は stack overflow で abort、Python は RecursionError / ValueError で止まっていた) `example` 行の JSON は要求と同じ読み方 (`NaN` / `Infinity` と孤立した surrogate は読まない、同じ key は最後のもの、数は double) で両 reader が読む 要求の値の数字が 40 文字を超えれば型を持たない 境界の manifest (`alice-lol/tests/data/rule_limits.json`、各上限の 1 つ手前・ちょうど・1 つ先と JSON の形、`scripts/gen_rule_limits.py` が表から生成し `--check` を CI と preflight で掛ける) に両 reader が同じ結果と上限を名指す理由で答え (`tests/rule_law_limits.rs`、`scripts/test_law_rules.py` の `Limits`)、64 KiB 以下の項目は fuzz target `fuzz_rule_law_read` (CI の fuzz matrix と preflight) の seed
- `scripts/reader_tokens_check.py` (試験 `scripts/test_reader_tokens_check.py`): 規則の Law の 2 つの reader (`alice-lol/src/rule_law.rs` と `rule_law/*.rs`、`scripts/law_rules.py`) が標準ライブラリの空白 (`split_whitespace` / pattern の無い `trim` / `is_whitespace`、`split()` / 引数の無い `strip()` / `isspace` / pattern の `\s`) で区切る呼び出しを持てば fail する (conformance/TASK.md の区切りは空白とタブだけ、読んだ file 0 も fail) CI の wiring-guard job と preflight で実行 `rule_law.rs` の error message の trim も空白とタブだけにした
- 未配線の台帳 `docs/wiring-debt.md` (key / 未配線のもの / 閉じる条件) と `scripts/src_gap_check.py` (試験 `scripts/test_src_gap_check.py`): `#[ignore = "src gap: <key>: ..."]` の試験と台帳の行が両方向で対応すること、`--run` で各 src gap の試験を単独で全 feature で走らせて今も失敗すること (通れば ignore が古い、0 件実行も fail) を CI (wiring-guard の 3 OS と test の physics 枠) と preflight で検査する 最初の行 `legal-records`: 規則の Law の statute / contract / procedure を ALICE-Legal の記録に compile し、ALICE-Legal 自身の constructor が作り直した識別子と照合する試験 (`tests/legal_records_oracle.rs`) は、alice-legal を alice-zip / alice-det-math 1 つずつで link できるまで ignore
- 契約の規則の Law `kind contract` (conformance/TASK.md「Contract (`kind contract`)」): `party` / `created` / `condition <label> decided by <law id>: <説明>` / `obligation <label> <party> to <party> <額> <通貨> due <time>` の行と `currencies` 行 (債務は money、1 契約 1 通貨) 要求 `{"now", "fulfilled", "met"}` に ALICE-Legal の `Contract::check_status` と同じ status (未履行で `now > due` なら breached、全て履行なら fulfilled、それ以外は active)、未履行の label、未履行の合計 (`owed`、範囲外は拒否)、全条件の成否を返す 識別子は kind tag `lol.law.contract/v1` と `CONTRACT_SEMANTICS_ID` (答えを実測した pin と `MONEY_SEMANTICS_ID` の fold) の下で通貨表・当事者・作成時刻・条件・債務を hash する `rule_law::ContractLaw` と `scripts/law_rules.py` が独立に読み、`laws/money-fixture/demo_sale.law` の識別子を照合、corpus は各期日の前後・履行の組・条件・型の違う要求を持ち、`law_corpus_cover.py` が 3 つの status と各債務の履行の有無を検査する
- 行政手続の規則の Law `kind procedure` (conformance/TASK.md「Procedure (`kind procedure`)」): 状態が手続の status (pending / in_progress / approved / rejected / completed、初期は pending)、event が step の種類 (application / review / approval / rejection / amendment / notification / completion) の machine で、各 `on` の行き先は ALICE-Legal の `Procedure::add_step` が導く status (`rule_law::next_status`) と一致しなければ読まない (law はどの status でどの step を許すかだけを決める) 識別子は kind tag `lol.law.procedure/v1` と `PROCEDURE_SEMANTICS_ID` (status の表・読める形・答えを実測した pin と `RULE_SEMANTICS_ID` の fold)、同じ行の machine とは別の識別子 `scripts/law_rules.py` が独立に読み、`laws/spike/demo_permit.law` の識別子を照合、corpus は machine と同じ
- 法令の規則の Law `kind statute` (conformance/TASK.md「Statute (`kind statute`)」): `title` と `clause <label> <kind> [of <clause>] [from <time>] [until <time>]: <text>` の行、kind は obligation / prohibition / permission / definition / penalty / exception (ALICE-Legal の `ClauseKind` と同じ)、exception は親を持つ、時刻はナノ秒が 64 bit に収まる 18446744073 まで (`MAX_LEGAL_TIME`)、`from` が無ければ版の開始 (版でなければ 0) 要求 `{"at": <time>}` に効力のある clause の label を file 順で返す (`[from, until)`、1970 より前の時刻はどれも効力なし) 識別子は kind tag `lol.law.statute/v1` と実測の pin を fold した `STATUTE_SEMANTICS_ID` の下で title と各 clause (label / kind / 親 / 期間 / text) を hash する 版と差分も同じ枠 (`clause <label>` が差分の key) `rule_law::StatuteLaw` / `StatuteClause` / `ClauseKind` (ALICE-Legal の `StatuteTree` に移せる形) と `scripts/law_rules.py` が独立に読み、`laws/spike/demo_statute.law` の識別子を `rule_law_ids.py` が記録して Rust と照合、corpus は各 clause の境界と 1 つ手前の時刻、型の違う `at` を持ち `law_corpus_cover.py` がそれらと各 clause の効力の有無の両方を検査する
- 金額の型 `money` (conformance/TASK.md「Types of values」「The currency table」): 値は `"<最小単位の整数> <通貨 3 文字>"`、範囲は i128 (-2^127 から 2^127 - 1、2^63 を超える額も正確に比べ、足し引きする) 浮動小数点を通らない 通貨と最小単位の桁数は版を持つ table law (`x-input code text`、値 `e<桁数>` が既知の通貨) で、money を使う law は `currencies <識別子>` でその表を名指し、表の識別子は law の識別子に入る 表に無い通貨は入力なら拒否、定数なら読まない 比較と `+` / `-` は同じ通貨の最小単位の整数だけで行い換算しない 通貨が違う値が出会うか範囲を出ると拒否 (定数同士なら読まない)、`and` / `or` が評価しない演算は拒否しない `rule_law::rule_law_from_file_with` と `scripts/law_rules.py` の `parse(.., currencies=)` が独立に読み、`laws/money-fixture/` (通貨表 2 本、手数料上限の述語、手数料の帯の表) の識別子を `rule_law_ids.py` が記録して Rust と照合 reader は通貨表を `LOL_LAW_DIR` の中から識別子で探す (example `rule_conformance`、`law_rules.parse_file`) corpus は money の境界 (比べる相手の額と ±1、足し引きの式も)、額の範囲の両端と 1 つ外、表の他の通貨と表に無い通貨、money でない書き方を持ち、`law_corpus_cover.py` がそれらの有無を検査する CI と preflight は `laws/money-fixture` も採点する money を使う law は自分の semantics (predicate は `MONEY_SEMANTICS_ID`、table は `MONEY_TABLE_SEMANTICS_ID`、money の振る舞いを実測した pin と既存の semantics の fold) で hash し評価する (money を使わない law の識別子は変わらない)、版の `semantics` 行もそれを名乗る money の rule set は `RuleSet::from_files_with` / `resolve_delta_with` / `edition_text_with` と `law_rules.resolve(.., currencies)` に通貨表を渡して読む
- 規則の集合 `rule_law::RuleSet` (`from_files` / `law_ids` / `evaluate_as_of` / `evaluate_edition`): 1 つの domain の版を最初の版から 1 本の鎖に解決し (最初の版は 1 つ、各版を置き換える版は高々 1 つ、domain は 1 つ、期間に隙間も重なりも無い)、日付で効力のある版、または識別子で名指した版で答え、その版の識別子を返す 古い版も残り、知らない識別子は他の版に代えずに error 版ごとの凍結した例 (`laws/<domain>/<edition>/examples.jsonl`、`scripts/edition_check.py --freeze` が版を足す時に 1 回だけ書く) と台帳 (`laws/<domain>/EDITIONS.toml`) を `edition_check.py --check` (CI と preflight、試験 `scripts/test_edition_check.py`) が検査する: 台帳と file の一致、鎖と期間、凍結した例を各版が今も同じに答える、隣の版と答えが違う例がちょうど後の版の `changes` の名前、比べた件数 0 は fail Rust 側も `tests/rule_law_oracle.rs` で凍結した例を `RuleSet` で答え直し、`changes` と差分の一致を確かめる example `rule_set`
- 版を差分で書く (conformance/TASK.md「A later edition written as a delta」): 2 版目以降は `.delta` に 5 行の見出しと、前の版の body への操作 (`replace <key>: <line>` / `remove <key>` / `add <line>` / `add after|before <key>: <line>`) と `changes <name>` だけを書く body は読まれる行 (見出しと人向けの行を除く、行末の空白を落とす)、行の key は `row` / `require` の label、`const` 等の名前、`on` の `to` より前の語 版の解決した text (見出しを決まった順に、続けて body) を読み、識別子もその text で決まる 前の版の識別子・domain の不一致、無い key への操作、ある key の add、key を変える replace、同じ key の 2 行は解決しない `rule_law::edition_text` / `rule_law::resolve_delta` と `scripts/law_rules.py` の `resolved_text` / `resolve` は独立に同じ text を作り、`laws/demo-tax/` の y2026 / y2027 は差分の版になった (`rule_law_ids.py` が解決した text の識別子と SHA-256 を記録し Rust と照合)
- 規則の Law の版 (conformance/TASK.md「Editions of a rule set」): 規則の Law は 5 行 `domain` / `edition` / `supersedes first | <id>` / `effective <time> [until <time>]` / `semantics <id>` で規則の集合の 1 つの版になる 5 行はそろって 1 回ずつ (欠け・重複・名前の字種・64 桁の小文字の 16 進・整数の時刻 (2^53 − 1 まで)・`until` が開始より後 を検査)、`semantics` は読み手が評価する意味論 (`RULE_SEMANTICS_ID` / `TABLE_SEMANTICS_ID`) でなければ読まない 答えは見出しの無い file と同じで、識別子には入る (種類の tag は `lol.law.<domain>.<kind>/v1`、続けて版の名前・前の版の識別子・期間) `RuleLaw::edition` / `Edition` (domain / name / supersedes / from / until / semantics) `scripts/law_rules.py` も同じ読みと識別子を持ち、`laws/demo-tax/` の 2 つの版 (y2025 → y2026) を `rule_law_ids.py` が記録し Rust と照合する (laws/ は深さを問わず数える)
- CI (ALICE-Law G2): Law の max / min を呼ぶ library の関数を全て `scripts/g2_sites.toml` に載せ (21 関数、38 呼び出し)、各行に公開 API 経由の tie 試験か、ゼロの符号と NaN が観測できない理由を書く `scripts/g2_sites.py` (試験 `scripts/test_g2_sites.py`) が、行の無い呼び出し・消えた site や数の違う行・存在しない試験・試験も理由も無い行・比較 0 件を fail にする (wiring-guard job の 3 OS と preflight) `laser_pattern::density_hatch` の最初の線の tie 試験 (角の射影の Law min が -0 を選ぶ平らな箱) を足し、`alice-law-conformance.toml` の G2 を pass にした
- `scripts/alice_dup_check.py`: `cargo metadata --all-features` の解決結果で、同じ `alice-*` が 1 つの build に 2 つ (版か取得元が違う) link されていれば fail する (lock の無い crate でも読める、比べた件数 0 も fail) CI の wiring-guard job と preflight で workspace と `fuzz/` に掛ける
- `alice-lol/examples/intent_plan.rs`: intent の動詞 (`walk` / `grasp` / `release`) と合成 (`sequence` / `parallel`) で `Program` を組み、`registry_len` / `has_intent` と LOL の text を出す (workspace の中でこの API を使っていた `alice-lol-robot` が ALICE-Kinematics に移ったので、公開 API の使い方をこの example が示す)
- program の Law の参照 (`alice_lol::program_law`): kind `lol.law.program/v1`、意味論は `LOL_GEOMETRY_SEMANTICS_ID`、行は program の text 1 つ (`source`) の `alice_zip::law_ref::LawRef` (v2) を `program_law_ref` で作り、`resolve_program` が kind・意味論・行を確かめてから program を `SdfNode` に読む law の識別子は ALICE-Zip の v2 の識別子なので、受け手は byte 列だけで確かめ、mesh を受け取らずに形を作り直せる 試験の期待値は ALICE-Zip の独立実装 (Python) が書いた 依存: alice-zip の sibling を LawRef v2 の入った fec22a0 に上げた
- 表の Law (`kind table`、`conformance/TASK.md` の「Table」): `x-input` と `const` は述語と同じ、`value <名>...` (答えになる値、2 つ以上) / `row <label>: <値> when <式>` (上から試し、最初に成り立つ行の値と label が答え) / `otherwise <値>` (どの行も成り立たない時の値、row は null)、式は述語と同じで `hmac_sha256` は無い 答えは `{"value", "row"}` 例は `laws/spike/power_mode.law` (電池・熱・frame の落ちから電力の段を決める) Rust の読み手 `rule_law` (`RuleKind::Table` / `RuleLaw::Table` / `TableLaw`) と Python の読み手と corpus 生成 `scripts/law_rules.py` (比べる値ごとに 1 少ない・同じ・1 多い整数、比べない text を足した全組み合わせ、4096 を超えると失敗、どの組み合わせも届かない行があると失敗) の 2 実装を生成した corpus で突合 (規則の Law 226/226)、`controls.sh` に REF_BUG 21 (最後に成り立つ行を取る、power_mode の 98 中 68 が落ちる) 識別子は `TABLE_LAW_KIND` (`lol.law.table/v1`) と `TABLE_SEMANTICS_ID` (`ec2652c7436c40f93a923d23eaed410d45636e68a184cb3b1f9ebc9e6e16d3e2`、行の順の pin `d1f2aedf5cfccda3f67a8b538ecaae2020618f3eccb9186cd000819ffe5f2bab` と `RULE_SEMANTICS_ID` の fold) で、`RULE_SEMANTICS_ID` と機械・述語の Law の識別子は変わらない (`laws/spike` の 4 件の識別子の試験は不変) conformance の corpus は 637 件 (MIN_VECTORS)
- 監査の Law の系列の量 (`x-series <名前> = flashes_above(<入力>, <窓>, <変化>, <暗い側の上限>, <上限>)`、`alice_lol::law_input::SeriesExpr`): 一定の間隔で測った値の列 (輝度など) を `<変化>` の幅の hysteresis で極値にまとめ (`<変化>` 未満の戻りは上昇・下降を分けない)、暗い側が `<暗い側の上限>` 未満の極値の間の変化を遷移とし、連続する `<窓>` 個の標本で向きが逆の遷移の組 (WCAG 2.3.1 の点滅、遷移は交互に並ぶので遷移 2 つ) を 1 回の点滅として数えた最大から `<上限>` を引いた値 (0 未満は 0) にする 系列を宣言した Law の識別子だけに `AUDIT_SERIES_SEMANTICS_ID` (振る舞いから計測、`scripts/id_move.toml` に追加) が入り、他の監査の Law の識別子は変わらない 例の Law `laws/audit/flash_three_per_second.law` (WCAG 2.2 の 2.3.1、1 秒 = 60 標本に 3 回まで) と `motion_frame::luminance_series` (参照 frame の平均輝度の列)、`examples/motion_check.rs --flash`
- 動く単語の参照 frame (`alice_lol::motion_frame`): glyph の形 (`alice_sdf::sdf2d::Sdf2dNode`) と位置の並びに動きの Law を掛け、決定論の raster で 1 byte / pixel の frame にする (128 px / em、pixel の中心で標本、1 pixel の縁、glyph の最大値、u8 は半分を上へ、有限でない値は 0) `frame_hash` は `FRAME_SEMANTICS_ID` (raster の振る舞いから計測、`scripts/id_move.toml` に追加) と大きさと pixel の SHA-256 heartbeat の 4 時刻の hash を記録し、CI の geometry digest job (Linux / Windows / macOS、debug / release) と frame-targets job (wasm32-wasip1 を wasmtime で、iOS simulator、`scripts/frame_targets.sh`) が同じ値を要求する GPU の描画は許容差で比べ、hash にはしない
- 法則への参照 (`alice_lol::law_ref::LawRef`): law の識別子・書いた時の意味論の識別子・law が宣言する全 param の値 (宣言順) を byte 列にする 配置は layout の Law `laws/layout/law_ref.layout` で 1 回だけ宣言し、試験は全ての 1 byte の変更と切り詰めを宣言と `from_bytes` の両方で読んで一致を見る `resolve_motion` は意味論の違い・law text の違いを両方の識別子を名指す error にし、param の名前と順・範囲を照合する (G7 の exchange 行、G8 の書き手)
- 動きの Law (`kind motion`、`alice_lol::motion_law`): 文字の並びが時刻とともにどう動くかを law file に書く 名前付きの param (既定値と範囲)、loop の長さ `period` と glyph ごとの遅れ `stagger` (どちらも整数 ms に丸める)、`let`、固定の channel (`offset_x` / `offset_y` / `scale` / `rotate` / `dilate` / `alpha` / `luminance`) 時刻は整数 ms で、周期の位置 (`phase` / `cycle`) は整数から計算し、式は research の Law と同じ評価器 (FMA なし、関数は alice-det-math)、channel は最後に 1 回だけ `f32` にするので、同じ law・param・時刻は全端末で同じ bit になる 識別子は種類の tag `lol.law.motion/v1` と、振る舞いから計測した `MOTION_SEMANTICS_ID` で作り (`scripts/id_move.toml` に追加)、`LOL_SEMANTICS_ID` には入れない 例の law `laws/motion/heartbeat.law` と `examples/motion_check.rs`

- 規則の Law (`conformance/TASK.md` の「Rule laws」): law file の新しい種類 `kind machine` (状態機械: `mode` / `state ... initial` / `event ... guard` / `on <event> from <state>... to <state> [when <式>]` / `allow <名> when <式>`、request は 1 step、`on` の行は file の順に試し最初に一致した遷移を取る、一致しなければ `refused` で状態は変わらない、`allow` は step の後の状態で評価) と `kind predicate` (型つき入力の述語: `x-input` の型 `integer` / `time` / `text` / `bytes` / `bool` / `record(...)`、`x-split` / `x-bind` で text を分けて読む、`require <label>: <式>` を file の順に評価し最初に成り立たない label を返す、形が合わなければ `shape`、`example` の行が成り立つことを読む時に確かめる) と、両方の名前つき定数 `const <名> <型> = <literal>` 答えは厳密な値 (text / bool / null) で、`run_conformance.py` の新しい vector の種類 `exact` が型まで比べる
- `alice_lol::rule_law`: 規則の Law の読み手 (`rule_law_from_file`) と答え (`RuleLaw::respond`)、識別子 `RuleLaw::law_id` (種類の tag `lol.law.machine/v1` / `lol.law.predicate/v1`、注記・人向けの行・空白・`example` は識別子に入らず、宣言・`on` と `require` の順・label・式は入る) 意味論の pin `RULE_SEMANTICS_PINS` (振る舞いから計測、試験が再計算) の fold `RULE_SEMANTICS_ID` を使い、`LOL_SEMANTICS_ID` には入れない ⇒ 既存の監査・研究の Law の識別子と stamp 済みの text は変わらない
- feature `crypto-calls` (既定で無効): 述語の `use alice-sign hmac_sha256` で alice-sign の HMAC-SHA256 を呼び、bytes の等号を定数時間で比べる feature が無い build でもその Law は読めて識別子も同じ、答えは `Answer::Unsupported`
- `laws/spike/` に規則の Law 4 本 (`consent_choice` = 同意の状態機械、`session_cookie_valid` = 署名つき cookie の有効条件の述語、`turnstile_override` = 重なる遷移で最初の一致を固定する機械、`display_name_valid` = UTF-8 の byte 長と等号の述語)
- conformance: `scripts/law_rules.py` (標準 library だけの読み手と corpus の生成: 機械は全 step、述語は example・比較の境界・byte と部分の変更・崩れた形・型違い・欠けた入力) と試験 `scripts/test_law_rules.py`、`gen_corpus.py` / `law_corpus_cover.py` (機械の全 step と述語の各条件を単独で破る vector が無ければ失敗) / `ref_impl.py` / `law_schema.py` の対応、`examples/rule_conformance.rs` (Rust の読み手) を生成した corpus で採点する `conformance/score_rules.sh` と `run_conformance.py --only-rule-laws` (規則の Law の vector が 0 件なら失敗)、`controls.sh` に必ず落ちる変種 REF_BUG 17-20 (最後の一致を取る / 遷移前の状態で allow / require を逆順 / `<` を `<=`)
- CI: conformance.yml に job `rules` (Rust の読み手を生成した corpus で採点)、ci.yml に `scripts/test_law_rules.py` と `scripts/law_tests.sh crypto` (feature `crypto-calls` の oracle を名指しで、0 件実行は失敗)、preflight にも同じ段
- byte layout の Law (`kind layout`) と新しい crate `alice-lol-layout` (`no_std` + alloc、依存は sha2 のみ、`alice_lol::layout` で再公開): binary 形式の field・長さ・順・版・digest・規則を law file に 1 回だけ宣言し、`decode` が bytes をその宣言で読んで field ごとの値を返す 拒否は宣言した label を持つので、実装側は自分の error の種類に対応づけて宣言と同じ入力で比べられる 件数と長さは残りの bytes と照合し (checked な算術)、`Budget` を超える確保の前に止まる 宣言も信頼しない入力として行数・行の長さ・条件式の深さを制限する 定数だけから作る `derive` (形式の識別子など) は bytes 無しで計算できる (`Layout::derive_static`) 識別子 `Layout::law_id` は種類の tag `lol.law.layout/v1` と、この crate の振る舞いから計測した `LAYOUT_SEMANTICS_ID` で作り、`LOL_SEMANTICS_ID` には入れない (既存の監査・研究の Law の識別子は変わらない) 宣言は最初の行 `semantics <64 桁の 16 進>` で書いた時の読み方を名指せ、`parse` はあれば照合し、`parse_stamped` は必須にする (違えば両方の識別子を名指す `ErrorKind::SemanticsMismatch`) CI: `scripts/g7_boundaries.py` が workspace の member の `pub use` (crate 全体、別名の 1 item) を辿り、その member の公開の入口を再公開した path で分類させる
- 以前の識別子の一覧 (ALICE-Law G9): `law_id::PREVIOUS_LOL_SEMANTICS_IDS` (403359f6) と `geometry_id::PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` (251e73bf) は alice-lol 0.4.1 まで (alice-det-math 0.5.0 の世代) の識別子で、alice-det-math が同じ bit を再現すると確かめた世代 (`alice_det_math::PREVIOUS_SEMANTICS_IDS`) の行と一致することを試験が両方向で確かめる 分類 `law_id::check_lol_semantics` / `geometry_id::check_lol_geometry_semantics` は `alice_det_math::SemanticsCheck` (`Verified` / `VerifiedPrevious` / `Mismatch`) を返す 0.4.2 で 403359f6 → d81c2cbb / 251e73bf → d1cbba69 と動いたのは同じ bit の再現 (alice-det-math 0.5.1 の再測定) で、`scripts/id_move.toml` の `previous` / `previous-tests` で検査器がその試験を一覧のまま (通る) と旧値を抜いた写し (落ちる) で走らせる alice-det-math の要求を `0.5.1` 以上にした (一覧の導出に 0.5.1 の `PREVIOUS_SEMANTICS_IDS` が要る) 読み手 (`semantics(<id>, ...)` の包みを読む `parse_lol` / `parse_program` / `parse_declared` とその `*_stamped`、law text の `semantics <id>` 行を読む `parse_law` / `parse_law_stamped`) は識別子をこの分類で照合し、`Mismatch` だけを `ParseErrorKind::SemanticsMismatch` として断る 0.4.1 が書いた識別子 (同じ bit) の text はこれまで不一致として断られていたが、包みの無い text と同じ値として読む
- 型の消える境界の識別子 (ALICE-Law G7): `lol!` の展開は `alice-lol-macro` の識別子 (`EXPANSION_ID_HEX`、probe corpus の展開を正規化した token 列の SHA-256) を持ち、`alice-lol` は自分の値 (`macro_id::EXPECTED_MACRO_EXPANSION_ID`) と違えば両方の識別子を名指す compile error にする text は `semantics(<64 桁の小文字 16 進>, ...)` で包める (監査 Law は最初の行 `semantics <16 進>`): `parse_lol` / `parse_program` / `parse_declared` / `parse_law` は包みを任意で読んで照合し、交換用の `parse_lol_stamped` / `parse_program_stamped` / `parse_declared_stamped` / `parse_law_stamped` は包みを必須にする 包みの無い text は従来どおりに読む
- `ParseError::kind` (`ParseErrorKind::Syntax` / `SemanticsMismatch { ours, theirs }` / `SemanticsMissing`): 識別子の不一致と欠落を構文の誤りと別の種類で返す
- CI: `scripts/g7_boundaries.py` が alice-lol の公開の入口のうち text・bytes・reader を取るものを全部 `scripts/g7_boundaries.toml` に分類させ (exchange / authoring / local)、公開する 2 crate の source に `extern` の ABI・`no_mangle`・`export_name`・wasm-bindgen・PyO3・`dyn Any`・`downcast`・build script・外向きの crate type が無いことを見る `scripts/g7_macro_pairing.py` は別の識別子の `alice-lol-macro` で展開した `lol!` が両方を名指して compile できないことを確かめる
- CI: `scripts/disallowed_methods_allow_reasons.py` が clippy::disallowed_methods を下げる属性をすべて読む `#[expect(...)]`・`#[warn(...)]`・`#[cfg_attr(..., allow(...))]`・`clippy::all` / `clippy::style` の段の変更は理由を読めないので失敗にし、下げてよいのは理由付きの `#[allow]` だけにした (libm と max / min の禁止に効く)
- CI (ALICE-Law G8): `scripts/sdf_writers.py` (試験 `scripts/test_sdf_writers.py`、設定 `scripts/sdf_writers.toml`、生成物 `scripts/sdf_writers.lock` と `.github/clippy-writers/clippy.toml`) が、alice-sdf 自身の書き出しの数え上げ (pin の rev の `scripts/provenance_writers.py`) と alice-lol が有効にする feature での alice-sdf の公開 API (日付を固定した nightly の rustdoc JSON) を file と名前で突き合わせ、食い違いは分類 (`[[outside]]` に理由付き) を要求する 結果の 55 個 (`*_with_stamp` 以外) について (1) alice-lol の公開の `use` (`#[doc(hidden)]` と private module の中も) が書き出し・それを含む module・書き出しの method を持つ型に解決すれば失敗 (2) 本体の 2 回目の clippy (書き出しだけの設定、`--force-warn clippy::disallowed_methods`、workspace の member を clean してから、1 つ以上を新しく lint したことを確認) が書き出しの呼び出しを報告すれば失敗 2 回目は全 feature と既定の feature の 2 通りで走らせ、どちらでも compile されない cfg (clippy・target・debug_assertions・独自の cfg・feature の on と off の混在・既定の feature の否定) の下に本体の code を置くこと自体を失敗にする 読む file は rustc が実際に読んだもの (dep-info、include! と #[path] の file も入る)、manifest に無い cfg は unexpected_cfgs で失敗 守る範囲は手癖や生成された code の形で、回避を狙って書かれた code (proc macro・build script の生成物・関数 pointer・依存 crate の macro・linker) は対象外と明記 source の allow / expect / cfg_attr / lint group では下げられないので、wrapper・別名の import・その場の macro も止まる canary も同じ設定で lint して 55 個それぞれが自分の path で 1 回報告されることを見る 残る呼び出しは roblox_export の `node_to_obj_roblox` の `export_obj` だけ (alice-sdf に stamp 付きの OBJ が無い) で、`[[open]]` に挙げて 1 回ちょうどを要求する 依存 crate の macro の展開の中と試験の code は対象外 pin の移動・数え上げの変化・feature の変化・設定や canary と lock の不一致は `--write` までやり直しを要求する ci.yml の `sdf-writers` job、試験は wiring-guard (3 OS) と preflight
- CI (ALICE-Law G11): geometry-digest の `scripts/run_tests.sh` に最小数を入れた `geometry_id_oracle=4` と `golden_compare=9` (照合の歯の試験が 1 件でも `#[ignore]` や削除で減ると失敗する、`float_environment=2` と同じ形)
- CI (ALICE-Law G11): `conformance/g11.toml` に pass と宣言した gate ごとの検査器・それが捕まえるべき canary・何も比べなかった時に落ちる試験・共有 file の行を書き、ALICE-Law の `scripts/g11_table_check.py` を `.github/g11-table-pin` の rev で取得して SHA-256 を確かめてから検査する `scripts/g11_table.sh` を足した (行の無い pass の gate・解決しない参照・比較 0 件は失敗) wiring-guard job (3 OS) と preflight で走る `scripts/g7_boundaries.py` / `scripts/g7_macro_pairing.py` / `scripts/hash_iter_canary.py` に、何も読めなかった時に exit 2 になることの試験を足した
- CI (ALICE-Law G11 (c)): 他の ALICE crate と同じ中身で持つ file が ALICE-Law の共有 file の表の bytes と一致することを検査する `scripts/shared_files.sh` (表と検査器を `.github/shared-files-pin` の rev で取得し、各 SHA-256 を確かめる、違い・表に無い共有 path・比較 0 件は失敗) と試験 `scripts/test_shared_files.py` を足した (他の crate と同じ中身) wiring-guard job (3 OS) と preflight で走る `.gitattributes` で `*.sh` を LF に固定する (Windows の checkout が CRLF にすると比較が違う)
- CI (ALICE-Law G5): `.github/workflows/release-profile.yml` が Law の試験 (`scripts/law_tests.sh` の default と physics、各 target 1 件以上) を aarch64 (macos-latest) の release で走らせる (main と ci/** の push、path filter `.github/paths/release-profile.txt`) 測定では release の build を含めて 1 分 40 秒 `scripts/release_leg_check.py` (試験 `scripts/test_release_leg_check.py`) が、job の runner・`--release`・2 つの選択・Law の試験が build する member の path filter のどれかが欠けると失敗する `scripts/law_tests.sh` は追加の引数を各 `cargo test` に渡す 監査 Law の識別子の bytes を `law_id_oracle.rs` で固定した (これまでは識別子どうしの比較だけで、release でだけ変わる符号化を捕まえられなかった)
- CI (ALICE-Law G10): 本体で禁止する形を足した HashSet の union / difference / intersection / symmetric_difference と HashMap / HashSet の retain / extract_if (反復順に従う)、`std::process::id` と `std::thread::Thread::id` (OS が実行ごとに割り当てる値)、`std::env::var` / `var_os` / `vars` / `vars_os` (実行の環境) canary に形を 1 つずつ 残る穴として HashMap の明示の `into_iter()` と pointer から整数への cast を適合状況に記した
- CI (ALICE-Law G10): HashMap / HashSet の反復順 (OS 由来の種で実行ごとに変わる) も本体で禁止した 反復のメソッド (iter / keys / values / drain ほか) を本体用の clippy 設定の禁止に、hash 型の for ループを `clippy::iter_over_hash_type` に (canary `scripts/hash_iter_canary.py`) `scripts/entropy_deps_guard.py` は既定の feature で推移的に届く乱数・時刻の crate の数も (失敗にせず) 報告する
- CI (ALICE-Law G10): 本体の code が壁時計と OS 由来の乱数を使わないことを 2 段で検査する (1) 本体用の clippy 設定に `std::time::Instant::now` / `SystemTime::now` / `Instant::elapsed` / `SystemTime::elapsed` / `RandomState::new` と型 `RandomState` を禁止として足し (`scripts/clippy_lib_gate.toml`、canary に形を 1 つずつ、`duration_since` を clean の行に)、本体用の clippy に `-D clippy::disallowed_types` を足した (型の禁止はこれまで警告だった) (2) `scripts/entropy_deps_guard.py` (試験 `scripts/test_entropy_deps_guard.py`) が公開する crate (alice-lol / alice-lol-macro) の 通常・build の依存に rand 系 / getrandom / uuid / fastrand / chrono / time が無いことを cargo metadata で確かめる (公開する member を 1 つも読めない時は失敗) データ生成の binary の実行時間の報告は allow の理由 `cli-report:` で明示し、`scripts/disallowed_methods_allow_reasons.py` はこの理由を `src/bin/` の外では受け付けない
- CI: text の file の行末の検査 `scripts/check_eol.py` (試験 `scripts/test_check_eol.py`) と `.github/workflows/eol.yml` を足した `git ls-files --eol` で text の file が index か working tree で CRLF / 混在なら失敗 (`-text` と binary は除く、比べた数を出し 0 件は失敗)、workflow は ubuntu / macos / windows で走り、preflight にも同じ検査を足した (ALICE の crate で同じ中身の file) `.github/shared-files-pin` を ALICE-Law 1b32be3 に上げた (その表で行末の検査の workflow の行がこの bytes を target に持つ)
- CI: clippy の禁止一覧に ALICE-Law G1 の banned 25 名を f32 / f64 の両方で揃え (足りなかった 21 組を追加)、`powi` も両幅で禁止した 本体用の設定は glam の `Vec2` / `Vec3` / `Vec3A` / `Vec4` の `min` / `max` / `min_element` / `max_element` / `clamp` も禁止し、canary に各形を 1 つずつ足した 禁止一覧の 1 行に 2 つの entry が載った形を `scripts/clippy_lib_gate.py` が拒否する
- CI: README の ALICE-Law 節の検査 (law-readme-block.yml) を preflight でも同じに走らせる `scripts/law_readme_block_check.py` と試験 `scripts/test_law_readme_block_check.py` を足した (ALICE-DB と同じ中身の共有 file、workflow の check の引数と節の pin の生成器を使い、比較 0 件・件数の行なし・pin が無い・fetch の失敗は失敗、未 commit の入力は検査していないと表示) 試験は CI と preflight で走る
- CI (ALICE-Law G9): `scripts/id_move_check.py` (ALICE の識別子を持つ crate で共有、ALICE-Zip と同じ file) を追加 最新の `alice-lol-v*` tag の公開版と作業 tree で `LOL_SEMANTICS_ID` と `LOL_GEOMETRY_SEMANTICS_ID` の値を読み、動いたのに破壊的な版になっていない / CHANGELOG が両方の値を書いていない時に fail する (ci.yml の clippy job と preflight) 公開済みの 0.4.1 → 0.4.2 (patch で両方が動いた) を再現すると red になる
- CI (ALICE-Law G3): `tools/no-outer-fneg-of-fma` を wiring-guard job (3 OS) と preflight で `cargo test --locked` / `cargo run --locked` で build・試験するようにした tool の `Cargo.lock` が無い・ずれている時に解き直さず失敗する (全 repo の写しも同じ形で走らせる)
- CI (ALICE-Law G3): fma の結果全体を negate する形を、最適化後の LLVM IR で検査する `scripts/fneg_fma_ir_check.py` (試験 `scripts/test_fneg_fma_ir_check.py`) を追加 alice-lol を release で `-C link-dead-code` 付きで IR に出し、`fneg` / -0.0 からの `fsub` / -1.0 との `fmul` / 符号 bit の `xor` を `fpext` / `bitcast` / `phi` / `select` / vector の要素操作を辿って `llvm.fma` / `fma` 呼び出しまで戻り、crate 自身の source 行で報告する (inline 展開の連鎖のうち compile unit の directory 配下の file の最初の位置) inline 展開の後を読むので、helper 関数や closure の戻り値、別名、cast、field を通った negate も同じ形になる (構文木では見えない) IR に出た fma 呼び出し数を target ごとの下限 (`scripts/no-outer-fneg-of-fma-allowlist.toml` の `[[ir]]`) と比べ、.ll が無い・空・下限が無い・source に fma があるのに IR が 0 件、のどれも失敗 新しい `.github/workflows/g3-ir.yml` が x86_64 (ubuntu-latest) と aarch64 (ubuntu-24.04-arm) で、source・manifest・toolchain・検査自身の変更時と毎週実行 (stacker → psm の build script が C を compile するので各 target は native の runner)、preflight は host の build を検査する `tools/fneg-fma-ir-probes/` の 47 個の probe (negate する 35 形と安全な 12 形) を両方の検査の試験で共有し、試験の時に pin した rustc で compile する (IR は commit しない) `tools/no-outer-fneg-of-fma` (構文木の前段検査) を全 repo で同じ file として使えるよう一般化した: workspace でない repo は root package を走査、fma の族 (`fma` / `fmaf` / `fmaf32` / `fmaf64`、aarch64 の `vfma*` / `vfms*`、x86 の `_mm*_fmadd` 等) と negate の書き方 (`Neg::neg(x)`、`/ -1.0`、`*= -1.0`、符号 bit の反転、SIMD の各形) を追加、`as` / `From` / `if` / `match` の枝を通った fma と `let` の別名・遅延初期化も追跡、定数 (`-0.0` / `-1.0` / 符号 mask) は literal に加えて file 内でその値だけに束縛された `const` / `static` / `let` の名前でも認識、SIMD の -0.0 は整数の符号 mask の reinterpret も認識、fma の族の改名 import と値としての使用 (`let f = f32::mul_add;`) は失敗、macro の中の名前は識別子だけを見る (文字列 literal の中は数えない) allowlist を `scripts/no-outer-fneg-of-fma-allowlist.toml` に移し (path / 行の文字列 / 件数 / 理由、tests/ と examples/ だけ)、必須の `expected-fma-calls` / `expected-src-fma-calls` を見つけた数と完全一致で比べる (fma が無い repo は 0 を宣言、旧来の「0 件は失敗」を置き換え) 正規表現版 `scripts/no_outer_fneg_of_fma.py` も同じ allowlist を読む
- CI (ALICE-Law G14): 浮動小数点の結果を変える build の flag を静的と動的の 2 段で検査し、round-to-nearest-even と subnormal が flush されないことを実行時に確かめる (ALICE-DB と同一の `scripts/build_config_guard.py` / `scripts/build_flags_check.py` / `scripts/run_tests.sh` と試験、`alice-lol/tests/float_environment.rs`) 静的は workspace 全体の設定・script・Rust を comment を除いて読み、`target-cpu=native`、素の literal でない target-cpu / target-feature / llvm-args の値、command や file から取った RUSTFLAGS、fast-math 系の flag、sse / sse2 を外す target-feature を検出する 動的は新しい target dir で `cargo check -v -p alice-lol` を走らせ、cargo が rustc に実際に渡した flag を読む 静的は wiring-guard job (3 OS)、動的は同 job の ubuntu / macOS (default / all-features / no-default)、実行時の試験は geometry-digest job (3 OS × debug / release) で `float_environment=2` として実行し (片方を `#[ignore]` にする・cfg で外す・名前を変えると step が失敗する)、preflight にも同じ step を足した `alice-law-conformance.toml` の G14 を fail-known から pass にした
- CI: libm を直接依存に足した時に G1 の禁止 (clippy.toml の `libm::` path と `scripts/libm_ban_check.py`) が無ければ失敗する検査 `scripts/libm_dependency_guard.py` (試験 `scripts/test_libm_dependency_guard.py`) を docs job (3 OS) と preflight に追加 (ALICE-DetMath と byte 一致)
- 単位の宣言 `units(<unit>, <purpose>, <program>)`: program が自分の数値が何かを root で言う (入れ子は不可) 単位は `mm` / `cm` / `m` / `in` と、物理的な大きさを持たない `world` (`render` 専用)、用途は `print` / `render` 一覧は `alice-lol/language/constructs.toml` の `unit` 表と `purpose` が正典で、文法 (`lol.gbnf`) はそこから生成し、`units::Unit` / `units::Purpose` が一致することを `alice-lol/tests/units_table.rs` が確かめる 読む入口 `runtime_parser::parse_declared` (`units::Declared` を返す) を足し、`parse_lol` / `parse_program` は宣言を黙って捨てずに error を返す 書き出しの設定 `print_export::declared_config`: 宣言があれば倍率は単位の mm、範囲は形の外接箱 (alice-sdf の解析的な外接箱、扱えない node を含めば ±1000 mm の区間演算の探索) に格子 2 cell の余白で、外接箱が決まらない形は切り取らずに `ExportError::Units` で止める 宣言が無ければ今までどおり呼ぶ側の `PrintConfig` で書き出し、警告 `LOL-U001` (`units::Diagnostic`) を `ExportStats::warnings` に入れる `lol_to_stl` / `lol_to_3mf` / `lol_to_fbx` はこの設定で書き出す oracle: 球の直径・箱の辺・単位の換算 (cm / m / in) が閉形式と格子 2 cell 以内で一致、±2 の箱の外に置いた形も切れない、文法と parser が 20 通りの組で一致 (`alice-lol/tests/lol_gbnf_test.rs`) 単位の倍率・範囲・探索端の検査・宣言の拒否・警告を 1 つずつ壊すとそれぞれ失敗する
- `constructs.toml` の行に引数の種類 `args` (H 1 増やすと形の全体の大きさがある軸で 2 増える長さ (半径・半分の寸法・外側への丸め) / L それ以外の長さ / I 長さの逆数 / A 角度 / C 個数・id / R 比 / X 構文の側に固定の長さがあり換算できない数、例 `pyramid` の底面は 1 単位、`displacement` の周波数は 5 / 単位) を足した (文書の program と学習用の例に出る 82 構文) 生成器は長さが rule の数値の個数と合わない行で失敗する 単位の換算は H と L を k 倍、I を k で割り、X を含む program は換算しない H と L の区別は `alice-lol/tests/args_kinds.rs` が測る (H を持つ構文ごとに、引数を 0.4 増やすと外接箱 (alice-sdf の解析的な外接箱、扱えなければ書き出した mesh) がある軸で 0.8 増えるのは H の時だけ、89 引数) 他の引数で大きさへの効き方が変わる半径は L にした
- 文書の単位の段落を `constructs.toml` の `unit` 表から生成する `scripts/gen_units_doc.py` (印 `<!-- units:begin -->` / `<!-- units:end -->` のある追跡された文書すべて、`--check` が比べる、印の無い文書が 0 件・印の対が崩れている時は失敗) 試験 `scripts/test_gen_units_doc.py`、CI (wiring-guard job) と preflight で走る
- 監査 Law の項 `includes <key> <value>...`: 実測の組 (文字列の list) が列挙した値をすべて含むこと (他の値があってもよい) を求める 例: lint の設定が少なくともこれらの method を禁じる `expect` と同じ主張の段で file の順に見て、key が測られていなければ `Undecided`、値が 1 つでも欠ければ `Breaks` (subject は key、実測は欠けた値) 順序と重複は両側で無視し、値は文字列として比べる `Clause::Includes` / 文法の `lawincludes` / `law_id` の新しい項の種類 (既存の Law の識別子は変わらない) / 適合の仕様 `conformance/TASK.md` / 参照実装と corpus 生成器 / probe 6 件 / 適合の corpus の Law `laws/spike/lint_bans_include.law` (corpus は 392 → 411 vector) / 「includes を集合の一致として読む」誤りが失敗する control (`REF_BUG=16`) 試験 `alice-lol/tests/audit_law_includes.rs` (実装の前に赤を確かめた)、文法と `parse_law` の一致 (`alice-lol/tests/lol_gbnf_test.rs`)

### Changed
- 依存: alice-physics の要求を `>=6, <8` から `>=6, <9` にする (alice-lol と alice-world-auditor) Cargo.lock は alice-physics 7.0.0 のまま動かさない
- `lol.gbnf` の書き方を、ほかの GBNF の読み手でも読める形に揃えた: rule 名を `[A-Za-z0-9-]` だけにし (`name_1f` → `name-1f` など 64 件)、rule の本体を 1 行に収めた (継続行の `|` 264 行を連結、543 行 → 279 行) **文法が受理する構成子名は 1 文字も変えていない** (引用符の中の literal 530 件・文字クラス 11 件・rule 定義 116 件が前後で一致することを確かめた) きっかけは実測で、ある llama.cpp の build (`b1-edd2b70`) は rule 名の `_` を `expecting newline or end at _<tail>`、継続行を `expecting name at | <tail>` で拒否し、どちらも token を 1 つも出さずに異常終了する = **この 1 本の正典がほかの読み手では制約 decode に使えなかった** 2 行の最小文法で切り分け済 (`root ::= foo_bar` は異常終了、`foo-bar` は正常) 合わせて、bucket 名を文字列で引く 2 箇所 (`alice-lol-datagen` の random tree、試験の corpus 作成) の literal 31 件を新しい名前にした (引く側の名前が文法の定義と一致することを確かめた) 再発は `tests/lol_gbnf_test.rs` の `rule_names_and_layout_load_in_other_gbnf_readers` が止める (rule 定義が 50 件を下回ると fail = 読めていない時に素通りしない、`_` を 1 つ戻す変異と rule を 2 行に割る変異がそれぞれ red になることを同じ file の 2 試験で固定)
- **Behavior change:** `kind sequence` の `x-input` の型の text は空白とタブだけを区切りとし、他の空白文字 (no-break space / ideographic space など) を含む型は両方の読み手が同じ理由で拒否する (以前は型の前後と field の前の他の空白文字が読み飛ばされ、Rust と Python の読み手がそこで食い違い得た) 監査の Law の `x-input` は従来どおり conformance の参照実装に従う
- 依存: Cargo.lock の alice-physics と alice-physics-core を 6.0.0 から 7.0.0 (581fc7f3) に進める
- 依存: alice-physics の要求を `6` から `>=6, <8` に広げ、6 と 7 の両方を受ける Cargo.lock は 6.0.0 のまま動かさない
- 依存: Cargo.lock の alice-physics と alice-physics-core を 6.0.0 (ALICE-Physics main b909a796) に進める (他の行は動かさない)
- 依存: alice-physics の要求を `"6"` にする (`alice-lol` と `alice-world-auditor`、6.0 で入った `StepError` と step の `Result` を使うので 4 と 5 では build できない)
- **破壊的変更** alice-physics 6.0 に合わせる 6.0 で `PhysicsWorld::step` が拒否を `Result` で返すので、`alice-world-auditor` は拒否を捨てずに返す: `plan` の error は `PlanError` (`BudgetExhausted` / `StepRefused`、`StepRefused` の plan と拒否は `Box` で持ち error を小さく保つ) になり、`audit` は剛体の step の桁あふれによる拒否を従来どおり `Undecided(Overflow)` に、それ以外の拒否を新しい `UndecidedCause::StepRefused` にする (どちらも拒否された frame と拒否を持つ `StepRefusal`) participant の無い world では剛体の桁あふれは flag のままで step は `Ok` を返すので、`audit` は従来どおり flag も見る 試験は各 step の `Ok` を確かめ、`plan` には壁を持つ SDF collider の clearance が物体の半径を覆わない world を渡して、frame 0 の `WalledField` の拒否が返り物体が動かないことを確かめる
- Cargo.lock: alice-physics / alice-physics-core を 4.0.0 (073170fa) から ALICE-Physics main の 5.0.0 (f5d93c14) へ (要求 `>=4, <6` の範囲内) 同じ git source の alice-det-math も 313049a2 → 53f43408 に動く (src の差は asin / acos の doc 1 行、関数の pin は不変) LOL_SEMANTICS_ID / LOL_GEOMETRY_SEMANTICS_ID が pin するのは alice-det-math の関数だけなので識別子は不変
- `alice-physics` の要求を `>=4, <6` に広げた (alice-lol と alice-world-auditor) 追跡する Cargo.lock は 4.0.0 のまま (073170fa)、lock を作り直すと 5.0.0 を取る 休止の試験は frame 数の項目 (`frames_to_sleep`) から時間の項目 (`time_to_sleep`) に移り、反発の試験は着地を速度の符号で探す (接触は frame の内側で解けるので、高さの閾値では 2 回目以降の着地を読んでいた、期待値 e² は変えない)
- `laws/motion/` を `alice-lol/laws/motion/` に移した crate の package に入る場所に置き、同梱の Law を `include_str!` で読むため Law の本文と識別子は変わらない (`heartbeat` は 3d34f21e のまま)
- 試験: `tests/parse_corpus_dump.rs` の ignore を外した `LOL_CORPUS_DUMP` が無い時は同じ dump を組み立てて 1 文に 4 つの結果があることだけを確かめ、file は書かない (どの test の実行でも走る) `scripts/frame_targets.sh` は iOS simulator で直接走らせる試験 binary の前に cargo と同じ `Running` の行を出す (log の各 `running N tests` の塊を binary と対にできるように)
- 依存: alice-sign を 0.3 (main 8103766) に上げた (feature `crypto-calls` が使うのは HMAC-SHA256 と定数時間の比較だけで、bytes は同じ) 共有 file の pin を ALICE-Law c3adddd へ進め、`scripts/check_pipe_grep_q.py` とその試験は名前を bytes で受けて file system の符号化で復号する版になった lock の sha2 を 0.11.3 に上げた (0.11.2 は取り下げられた版)
- CI: `scripts/preflight.sh` を今の生成器で作り直し、生成器が導けない検査 (ALICE-Law の G11 self-check、release IR の fma 検査、公開文の検査、path 依存の分類) を `scripts/preflight.local.sh` に置いた 各 feature の `cargo test | tee` の log を読む step は、その leg の `cargo test` の直後に並ぶ
- CI: `scripts/release_roster.py` は preflight の `CLIPPY_CONF_DIR=".github/clippy-lib"` (生成器が値を引用符で囲む形) も読む 試験 `scripts/test_release_roster.py` の preflight 側の目印を生成された registry_consumer の行にした
- 依存: alice-sign の要求を 0.2 にして lock を更新した (feature `crypto-calls` のみ、ed25519-dalek 3 / curve25519-dalek 5.1.0 で RUSTSEC-2026-0620 の版を外す) HMAC-SHA256 の値は変わらない (rule law の oracle `scripts/law_tests.sh crypto` 47 件)
- CI (ALICE-Law G11): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 101363e に上げ、共有の写し 4 件をその表の bytes にした README の ALICE-Law の節をその版の生成器で作り直した `scripts/history_free_tests.py` の除外に、共有の試験の comment の 1 行 (履歴を読まない) を足した
- CI (ALICE-Law G11): `.github/shared-files-pin` と `.github/g11-table-pin` を ALICE-Law 01ed6777 に、`.github/public-text-pin` を新しい `scripts/public_text.sh` が求める ALICE-Law a5824065 (持ち主の ALICE-Audit と同じ) に進め、共有の写しを表が移行先とする各持ち主の main の bytes にした: `scripts/id_move_check.py` と試験、`scripts/fneg_fma_ir_check.py` と試験、`scripts/test_shared_files.py` (ALICE-Analytics)、`.github/workflows/public-text.yml` / `scripts/public_text.sh` / `scripts/test_public_text.py` (ALICE-Audit) README の ALICE-Law block を同じ rev で作り直した `scripts/history_free_tests.py` の除外の行を新しい `scripts/test_shared_files.py` の行 (pin の rev を取ってきた一時の repository を読む) に合わせた
- 依存: alice-sdf を main `adbbb13a` に上げた (同一平面の面の解析 `coplanar::coplanar_faces`、試験 `tests/coplanar_faces_oracle.rs` が使う) alice-det-math は fold の一覧だけが動いた `313049a2` に揃う (関数の振る舞いは不変) 3 つの lock (root / fuzz / clippy-lib-canary) を同じ source にした
- **Breaking:** `geometry_id::LOL_GEOMETRY_SEMANTICS_ID` が `66d222f0…` から `d00e70bd…` に変わる 原因は `filament_spool_holder` の peg の位置の修正 (下の Fixed): pin の表の template の木 (`8bd4332a…` → `be9e720b…`) だけが動いた 形が変わったので以前の識別子は `PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` に入れない 保存された識別子 `66d222f0…` は `check_lol_geometry_semantics` で `Mismatch` になる 再記録した正解: `tests/program_law.rs` (ALICE-Zip の参照 script で計算、同じ script が以前の値を再現する) / `tests/export_producer_stamp.rs` (場面は `sphere(1.0)` で変わったのは producer stamp だけ、新しい file に以前の識別子を戻すと以前の file と byte で一致、3MF は zip の entry ごとに比較) / `tests/emit_unstamped_unchanged.rs` と `tests/parse_without_semantics_wrapper.rs` (凍結した corpus の結果の dump は `filament_spool_holder` の 5 行だけが違う)
- **Breaking:** `geometry_id::LOL_GEOMETRY_SEMANTICS_ID` が `9b82c3c3…` から `66d222f0…` に変わる 原因は template の形の変更 (継ぎ目と膜、`pen_cup` の口、`can_rack` の作り直し): pin の表の template の木 (`0286cc07…` → `8bd4332a…`) と超越関数を通る template (`35eb5b0f…` → `c58dd24e…`) が動いた 形が変わったので以前の識別子は `PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` に入れない 保存された識別子 `9b82c3c3…` は `check_lol_geometry_semantics` で `Mismatch` になる
- `CanRackSpec::standard_2_tier()` と構文 `can_rack(...)` の前の縁の既定を 15 mm から 30 mm にした
- **Breaking:** `geometry_id::LOL_GEOMETRY_SEMANTICS_ID` が `42fbfa56…` から `9b82c3c3…` に変わる 原因は 2 つ: (1) pin の表に alice-sdf の形の意味 (`alice-sdf::SDF_SEMANTICS_ID`、literal `443238e4…`、試験は解決した alice-sdf の値と突き合わせる) の行を足した (alice-sdf を上げて形の意味が動けば必ず red になる) (2) 同梱の template の木が変わった (`tape_dispenser`、上から開けた形の外形、穴を開けた板 7 つ) ので `stdlib: template trees` が `e1d215d4…` から `0286cc07…` に、probe の `phone_dock` の台が変わったので `stdlib: transcendental routing` が `1afa100d…` から `35eb5b0f…` に動いた 以前の識別子の一覧には入れない (`42fbfa56…` の下では木と alice-sdf (bed9d564、`db7ff4a4…`) が違うので bit が再現しない、試験 `the_identifier_before_the_alice_sdf_row_is_refused`) 書き出しの主の識別子 `print_export::LOL_EXPORT_PRIMARY_SEMANTICS_ID` (alice-sdf の値の再公開) は alice-sdf を b54cd6c6 に上げたので `db7ff4a4…` から `443238e4…` に変わる program の Law の参照の bytes と識別子は ALICE-Zip の独立実装で計算し直した
- `geometry_id::stdlib_template_probe_digest` は `Result<[u8; 32], TemplateProbeError>` を返す (probe の文が parse できない・正規形に書けない時に panic せず型付きの error) `shelf_divider` / `try_shelf_divider` は検査 (`ShelfDividerSpec::validate` と同じ検査) が返す天板の抜き穴の中心をそのまま使って形を作り、穴の数え上げを 2 度しない `try_shelf_divider` は panic する経路を持たない (`shelf_divider` の文書どおりの panic は検査を通らない spec の時だけ) 識別子と形は不変 (`tests/geometry_id_oracle.rs` / `tests/shelf_divider_holes.rs`)
- **Breaking:** pattern registry と `certifications.yaml`: `certified_by` の `UserFieldTest` / `Both` を全部外した (10 項目、`UserFieldTest` → `None`、`Both` → `SimulationOnly`) どの項目も field test の日付が TBD で印刷の証跡が無く、9 項目は外部の python generator の出力で LOL の出力ではなかった CI gate (`pattern_passes_ci_gate`) を通らない pattern は 3 → 8 (hook_l / hook_j / container / shelf / shelf_divider が加わった) `SKADIS_PANEL_300X300` の説明の「ペグ穴 98 個」は誤り (LOL の板は 85 個) で直した field test のラベルには `field_test.date` (YYYY-MM-DD) と `field_test.evidence` (`{path, sha256}`、repo 内の file) が要る (試験 `tests/certification_evidence.rs`: yaml と registry の一致、日付 TBD・解決しない証跡・hash 違い・証跡なしの fixture は失敗、正しい fixture は通る) `docs/BAMBU_STUDIO_VERIFICATION.md` の「実プリント合格」「Field test 通過」「30lbs 荷重テスト済」の記述も外した
- **Breaking:** `ShelfDividerSpec::field_tested_560x250x120` を `assembled_560x250x120` に改名 (印刷の記録が無いので名前から外した) この spec の `shelf_divider` が作るのは組み立てて 560 幅になる片方 (280 幅の U 字) で、同じ部品を 2 つ印刷する (文書の「560 mm は分割印刷要」は誤りで直した)
- **Breaking:** `esp32_enclosure(...)` の LOL text で、USB の開口 (既定 9 mm) が壁の面 (くぼみの幅 `pcb_depth + 2 × pcb_clearance`) より広い spec は parse error になる (`SpecError::FloatLimit`、`kind = "usb_opening_width"`、`limit` = 面の幅、`value` = 要求した幅) これまでは開口が壁を丸ごと取り去った形を返していた
- 試験 `law_corpus_oracle` の到達性の判定: construct 自身の外接箱 (固定の ±2 の箱でなく) で、判定の格子の cell 中心を肉の中央へ動かし cell の半対角より深い点を端にして判定する (表面のすぐ内側の端は cell が表面を跨いで決着せず、固定の箱では実寸の容器の中の空のくぼみだけが入っていた) 開いた殻の容器 18 種の見本を同梱 template の実寸の引数にした (`REAL_SIZE_SAMPLES`) 決着率の下限の分母を、判定した件数から **corpus の全件** に変えた (対象外が増えるだけで率が上がらないように) 実測 45.5% (res 4) / 49.6% (res 8)、下限 0.45 判定できない construct (対象外) と解像度の上限に当たる construct は名前で固定 閉形式の確認: 実寸の箱は合格、離れた 2 つの立方体 (同じ大きさ / 60 mm と 6 mm) は違反 この判定は release で走る (`release-profile.yml` の Law tests)
- **Breaking:** **`fastener::counterbore` は座ぐりの下に板を `max(0.5 × 呼び径, 1.2)` mm 残す** (`counterbore_floor`、締結の設計の慣行、プリンタの限界とは独立) 厚い板では従来どおり頭高 + 0.5 mm の深さ (tree は bit で同じ)、薄い板では床を残す深さまで浅くなり頭が板の上に `頭高 − 深さ` だけ出る (`counterbore_depth`) 床より薄い板では座ぐりなし これまでは M4 の座ぐり 4.5 mm が 5 mm の板に 0.5 mm しか残さなかった (`vesa_mount(75, 5, 4)`) 変わりうる使い手: LOL の `counterbore(...)`、`vesa_mount` (座ぐりの時)、`l_bracket`、`t_slot_bracket_2020`、`curtain_rod_bracket`、`cavity::subtract_through_counterbore` 試験 `tests/analytic_counterbore.rs` (M4 / 5 mm で床 2.0・頭が 1.0 mm 出る、8 mm は bit で同じ、床より薄い板は座ぐりなし)
- **Breaking:** **`rounded_box(hx, hy, hz, r)` の数値の意味を外寸の半分にした (`box3d(hx, hy, hz)` と同じ外寸、角を r で内側に丸める、r は最小の半寸法まで)** これまでは `SdfNode::RoundedBox` に hx / hy / hz をそのまま渡していたので、外寸が hx + r / hy + r / hz + r になっていた (文書の「half-extents」と違った) `rounded_box` を使う既存の LOL program は外寸が r だけ小さくなる `emit` は外寸の半分 (`half_extents + round_radius`) を書く stdlib の `pattern_sdf` の helper も同じ関数を使い、角丸の部品が r だけ太っていたのが直った (`drawer_organizer` の外寸 252 → 250、仕切り 0.2 → 2.2 mm など) LOL の幾何の識別子が変わる (`LOL_GEOMETRY_SEMANTICS_PINS` の stdlib の行 `e161067d…` → `1afa100d…`、`LOL_GEOMETRY_SEMANTICS_ID` `f7b59df6…` → `41c29e6c…`、これを畳む program law の識別子も動く) 旧い識別子は bit が再現しないので `PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` に残さない 凍結した parse corpus の digest 2 つを記録し直した (前後の dump の差 285 行はすべて角丸の箱・座ぐり・mug を作る construct) 試験 `tests/analytic_rounded_box.rs` (面がちょうど ±h、角は r(√3 − 1) 外、`box3d` と面が一致、emit が外寸を書く)
- 依存: alice-zip を 0.12 に上げる (展開に上限を必須にした版、この crate は法則の型 / `LawRef` / `LawIdHasher` だけを使い展開と alice-zip の識別子は使わない、識別子は動かない)
- alice-llm を 5.0.0 (e8b8a1df) に上げ、要求を `"5"` にした (Cargo.lock は alice-llm の行だけ) `examples/prompt_to_sword.rs` は `Llama3Model::from_gguf` の `LoadError` を表示する (`into_iter().next()` の暫定の形を外した)
- alice-llm の要求を `"4"` から `">=4, <6"` に広げた (Cargo.lock は 4.0.0 のまま) alice-llm 5.0.0 で `Llama3Model::from_gguf` が `Option` から `Result` に変わるので、`examples/prompt_to_sword.rs` は両方で読める `into_iter().next()` にした (5 に上げる時に `LoadError` を表示する形に戻す、`llm-5-typed-error`)
- 破壊的変更: `LOL_SEMANTICS_ID` と `LOL_GEOMETRY_SEMANTICS_ID` は alice-det-math の識別子全体でなく、この crate が呼ぶ 11 関数の識別子 (`law_id::DET_MATH_FUNCTIONS` / `DET_MATH_PINS`、`alice_det_math::function_pin`) を畳む 両方の pin の表の `alice-det-math` の行は `alice-det-math::<関数>` の 11 行になった 呼ぶ関数の振る舞いが変われば識別子も変わり、呼ばない関数の変化では動かない 解決した alice-det-math で呼ぶ関数の識別子が動くと `assert_function_pins` で compile が止まる 識別子は `c71fed08…` → `6749fc17…` (法則) / `8ee0c1a3…` → `f7b59df6…` (幾何) 以前の世代 (0.5.0 / 0.5.1 / 0.5.2 at 2d01c63f) の識別子は `PREVIOUS_*` に入れない (版をまたぐ oracle が無い) 書き出し (STL / 3MF / FBX) は刻印の識別子だけが変わり、形の bytes は同じ (旧版の出力との byte 比較で確認)
- 依存: alice-det-math を `branch = "main"` + version "0.6" (0.6.1)、alice-zip と alice-sdf も `branch = "main"` + version (rev の固定をやめた) `alice-lol-ui` と clippy の canary も同じ CI の sibling の ALICE-LLM と ALICE-Physics を det-math 0.6 の main に上げた
- 依存: alice-physics / alice-llm / alice-sign も隣の checkout の path から git の `branch = "main"` + version (4 / 4 / 0.1) に `.github/alice-siblings` は空 (path 依存 0) git の依存として LOL を引く側で解決できるようにした
- CI (ALICE-Law G11): Law の固定を f4c7ffb にし (`.github/shared-files-pin` / `.github/g11-table-pin`)、その表が目標とする共有の bytes に `scripts/id_move_check.py` / `release_baseline.py` / `semver_gate.py` とそれぞれの試験、`test_libm_dependency_guard.py` を揃えた
- `alice-llm` の要求を `>=2, <5` に広げた 4.0.0 で変わった関数はこの crate から呼んでいない
- 依存を alice-sdf 5c8a364 にした (Catmull–Clark の `mesh::subdiv` を含む) この crate の書き出しと識別子は動かない (`scripts/id_move_check.py` で確認) `alice-lol-ui` / clippy の canary / fuzz の lock と `scripts/sdf_writers.lock` も同じ revision
- CI (ALICE-Law G9 / G11): 識別子の移動の検査器 (`scripts/id_move_check.py` と試験) を共有の新しい bytes にし、新しく足した associated const を受けるようにした 他の共有の file も ALICE-Law 40973a8a の表が計画した bytes にし、shared-files と G11 の表の pin を上げた 試験が履歴を読まないことの検査 (`scripts/history_free_tests.py`) に、新しい `scripts/test_shared_files.py` が ALICE-Law を一時 directory に fetch して読む行を理由付きで除外に載せた (この repository の履歴は読まない)
- `alice-world-auditor`: ALICE-Physics の減衰が 1 秒あたりの率 (`SolverConfig::damping_rate`、既定 0) になったのに合わせ、減衰なしの設定を `damping_rate: 0` に、1 frame (1/64 s) あたり 0.99 の保持率を率 `-ln(0.99) * 64` に書き換えた (監査する物理は同じ、例 `plan_rest_to_rest` と試験の判定は変わらない) 文書の「damping `1`」「既定の damping `0.99`」を減衰なし / 減衰がある場合 に直した
- **Breaking:** `SampleError` に `Refused { require, values }` を足した (proportion law の `require` が成り立たない値) `SampleError` を網羅して match する呼び手は腕を足す
- **Breaking:** 依存を alice-det-math 0.5.2 (git 2d01c63f、crates.io の 0.5.1 から git の rev へ、`sin` / `cos` の `|x| ≥ 2¹³`、`powf` の負の底、`powf64` (fdlibm `e_pow`)、`hypot` の両方 subnormal の bit が変わり `erf` が加わった版、識別子 `a2a11b9b`) にした `LOL_SEMANTICS_ID` は `d81c2cbb` から `c71fed08` に、`LOL_GEOMETRY_SEMANTICS_ID` は `d1cbba69` から `8ee0c1a3` に動いた (ALICE-Law G9) 動いたのは alice-det-math の entry だけで、振る舞いの pin はどれも動かない `LOL_SEMANTICS_BY_DET_MATH` / `LOL_GEOMETRY_SEMANTICS_BY_DET_MATH` に alice-det-math `a2a11b9b` の行を足した 識別子を入力に持つ試験の値が動いた: 監査の系列の Law の law_id (`tests/audit_series_oracle.rs`)、program の Law の参照の bytes と law_id (`tests/program_law.rs`、ALICE-Zip の独立実装 `scripts/law_ref_v2_reference.py` (19f6f2c1) で計算し直した) 回転の表 (`angle.rs`) は全ての行が 0.5.2 でも同じ bit で、表が名指す版だけを 0.5.2 にした
- **Breaking:** `law_id::PREVIOUS_LOL_SEMANTICS_IDS` と `geometry_id::PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` を空にした alice-det-math 0.5.2 (2d01c63f) は以前の世代を同じ bit として挙げない (`alice_det_math::PREVIOUS_SEMANTICS_IDS` が空) ので、alice-lol 0.4.1 まで (alice-det-math 0.5.0 の世代) の識別子 `403359f6` と `251e73bf` は以前の識別子でなくなり、`check_lol_semantics` / `check_lol_geometry_semantics` は `Mismatch` を返す 以前の世代の識別子は、その版が書いたものを読みその版自身の結果と bit で一致する試験 (版をまたぐ oracle) がある時だけ一覧に戻す (`an_earlier_generation_id_is_previous_only_with_a_cross_version_oracle`、試験 2 つ)
- **Breaking:** 依存を alice-sdf 19efcf7f と alice-zip 19f6f2c1 にした 書き出し (STL / 3MF / FBX、Roblox の FBX / OBJ) が主の識別子として書くものは alice-sdf の形式ごとの意味の識別子 (`alice:meaning_id`、binary STL は header の同じ位置) になり、`print_export::LOL_EXPORT_PRIMARY_SEMANTICS_ID` (= `alice_sdf::SDF_SEMANTICS_ID`) は `15107959` から `ad04549c` に動いた 書き出しの golden 7 つが動いたのは識別子だけで (f204e14 の出力と比べて、STL の本体は同じ、3MF は metadata の 2 行、OBJ と ASCII の FBX は識別子を除いて同じ、binary の FBX は key が 2 byte 短くなった分の record の offset だけ)、形は変わらない 読み戻しは `alice_sdf::provenance::read_with_producer` が返す `Stored` を `judge` で判定する
- **Breaking:** 上の書き出しで、テキストの形式の key が `alice:semantics_id` から `alice:meaning_id` に変わった (値も意味の識別子 = alice-sdf の `provenance::meaning_id` に変わった): 3MF は `3D/3dmodel.model` の `<metadata name="alice:meaning_id">`、ASCII STL は solid 名の `alice:meaning_id=<64 桁>`、OBJ は先頭の注釈 `# alice:meaning_id=<64 桁>`、FBX (binary と ASCII) は `FBXHeaderExtension` の `Creator` の `ALICE-SDF alice:meaning_id=<64 桁>` binary STL は header の同じ位置 (byte 9..41) に意味の識別子の 32 byte が入る `alice:semantics_id` の key を探して読む側は見つけられなくなる 読む側は `alice_sdf::provenance::read_with_producer` が返す `Stored` を `judge` で判定する (key と位置の違いを吸収する)
- CI: `.github/alice-siblings` の ALICE-Physics を b672ff2e、ALICE-LLM を f8d5ad9 に進めた (どちらも alice-det-math 2d01c63f を取る版、1 つの build に alice-det-math が 1 つだけ link される) `deny.toml`: git の取得元に ALICE-DetMath を足し、ALICE-LLM の license 例外 (AGPL) を外した (f8d5ad9 の alice-llm は `LicenseRef-Proprietary`、例外は使われていなかった) alice-det-math 2d01c63f は `publish = false` なので `[licenses.private]` の対象で、license の例外は要らない
- 破壊的変更: single-board computer 用の筐体と取付板の構文を一般名にした: 構文 `sbc_case` / `sbc_mount_plate`、型 `SbcCaseSpec` / `SbcMountPlateSpec`、preset `SbcCaseSpec::sbc_85x56_active_cooler` (85×56 mm 基板 + 冷却 25 mm) / `SbcMountPlateSpec::holes_58x49_vesa` (58×49 mm の 4 穴 + VESA の 4 隅) / `SbcMountPlateSpec::holes_58x23_bare` (58×23 mm の 4 穴) 旧名の別名は置かない (旧名で書いた program は未知の構文になる) 寸法・穴の配置・出力の形は変えていない 凍結 corpus の 4 text を新名にし、`parse_without_semantics_wrapper` / `emit_unstamped_unchanged` の digest を記録し直した 読みが変わっていないことは改名前後の全結果の dump (`alice-lol/tests/parse_corpus_dump.rs`) を `scripts/compare_corpus_dumps.py` で比べて確かめた (2866 行、名前を含む 20 行のうち 14 行は名前を戻すと一致、6 行は名前が 2 文字短い分だけ誤りの位置がずれて一致、異なる行 0)
- 破壊的変更: `rule_law::RuleKind` と `rule_law::RuleLaw` に statute / procedure / contract の variant を足し、両方を `#[non_exhaustive]` にした (外で全 variant を match していた code は `_` の腕が要る)
- 破壊的変更: 規則の Law (`kind machine` / `kind predicate` / `kind table`) の識別子 `RuleLaw::law_id` を ALICE-Zip の識別子 v2 (`alice_zip::law_id::LawIdHasher`) で作る (これまでは `alice_lol::law_id::LawIdHasher` = `alice-zip/law-id/v1` の domain・little-endian の整数) 種類の tag・意味論の識別子・hash する値と順は変わらず、byte の並びだけが v2 になったので、`laws/` の規則の Law 5 つの識別子はすべて動く `scripts/law_rules.py` に v2 の識別子の独立実装 (`law_id`) を足し、`scripts/rule_law_ids.py` がそれで計算した値を `alice-lol/tests/data/rule_law_ids_v2.txt` に書く (`--check` が CI と preflight で古い記録を落とす、比べた件数 0 も fail) `tests/rule_law_oracle.rs` は `laws/` の規則の Law がすべて記録にあり、Rust の識別子がその値と一致することを確かめる (固定していた旧い値 `SPIKE_IDS` / `POWER_MODE_ID` は削除) 監査・研究・動きの Law (`AuditLaw` / 研究の Law / `MotionLaw`) は f64 を hash するので、v2 の f64 の tag を持つ alice-zip に上げる時に同じく移す
- 破壊的変更: `alice-lol-robot` を workspace から外した (ALICE-Kinematics の workspace に同じ名前と API で移った、ALICE-Kinematics は alice-lol / alice-lol-humanoid を git で取る) Law の試験の一覧から `analytic_robot_law` を外し、release-profile の path から `alice-lol-robot/**` と、それだけが要っていた `alice-lol-humanoid/**` を外した `.github/alice-siblings` から ALICE-Kinematics を外し、README の crate の表と clone の一覧を合わせた
- 依存: alice-sdf を repository の外の path (`../../ALICE-SDF`) でなく ALICE-SDF の commit `3c7367f` の git で取る (`alice-lol` / `alice-lol-ui` / `scripts/clippy-lib-canary`、lock の alice-sdf は 1 つ) `.github/alice-siblings` から ALICE-SDF を外し、`deny.toml` の `allow-git` に足した `scripts/sdf_writers.py` は alice-sdf の commit を `alice-lol/Cargo.toml` の git の `rev` (40 桁) から読み、alice-sdf の source を `cargo metadata` が解決した package (その commit の 1 つだけ) から読む (試験 `Pin` 4 本) writer の名前は alice-sdf の `provenance_writers.WRITER_NAME` を固定した commit の source から読み (`sdf_writers.toml` に写しを置くと失敗する)、alice-sdf の数えに載る writer は名前によらず候補にする (以前の名前の正規表現は alice-sdf より狭く、`mesh_codec::encode_*` や `io::to_json_string` などの到達できる writer が候補から外れていた、writer は 85 個) alice-sdf が writer でないとする item (`provenance-not-writers.txt`) と `examples/` の writer は alice-sdf の一覧から読み、写した `[[outside]]` の行は失敗する (写していた 3 行を消した) 試験 `WriterName` 4 本・`AliceSdfLists` 4 本・候補 1 本 README のビルド手順の clone の一覧を合わせた
- alice-zip を隣の checkout の path でなく git の commit (`fec22a0`、版の要求は `0.11` のまま) で引く (`deny.toml` の `allow-git` に ALICE-Zip、`.github/alice-siblings` から ALICE-Zip を外した) 取り込みは commit の指定で決まり、隣の checkout の状態に依らない
- CI: `ci.yml` の `registry-consumer` job (公開する crate の package と crates.io の依存での build) を手動起動 (workflow_dispatch) だけにした `ci.yml` に workflow_dispatch を足した job が使う検査器の試験 (published_source_check / law_readme_block_check / package_integrity) は新しい `checker-tests` job で毎回走らせる preflight は同じ step を `PREFLIGHT_DORMANT=1` の時だけ走らせ、既定では PREFLIGHT-SKIP を出す
- 破壊的変更 (`conformance/TASK.md` の `reader` の契約): `kind audit` の行が無く `kind table` の行がある law file は表の Law になった これまでの `reader` はそれを unknown law (exit 2) として扱っていたので不適合になる 移行: `reader` は「Table」の節を実装する (Python は `scripts/law_rules.py`、Rust は `alice_lol::rule_law` を使ってよい) 破壊的変更 (Rust): `RuleKind` と `RuleLaw` (閉じた enum) に `Table` を足した これらを網羅して match する呼び出し側は `Table` の腕が要る 版は上げない
- Licence: `Apache-2.0` → `LicenseRef-Proprietary`
- Each crate directory holds byte-identical copies of `LICENSE-Proprietary` and `TRADEMARK_NOTICE`; the earlier licence texts are removed `scripts/license_check.py` checks every crate (not only the published ones) for `LicenseRef-Proprietary` and the two copies, and fails on a file of an earlier licence The root `Cargo.toml` states `[workspace.package] license = "LicenseRef-Proprietary"` and `publish = false` (members still state their own)
- The release is retired: no crate can be published (`publish = false` everywhere), `.github/workflows/release.yml` is removed, and CI / preflight no longer run the packaging check of a crate (`package_integrity.py --member` without `--patches`) `scripts/release_roster.py` now fails when a member can be published, when `release.yml` exists or a workflow line runs `cargo publish`, when a packaging check comes back, or when a "published crate(s) (...)" list is left, and prints how many publishable members it read (0 expected; reading no member is still exit 2)
- The Law-bearing set of ALICE-Law G7 / G10 / G13 (`alice-lol`, `alice-lol-layout`, `alice-lol-macro`) is now written once as `LIBRARY` in `scripts/release_roster.py` instead of being the release roster `g7_boundaries.py` imports it, `entropy_deps_guard.py` checks the members in it (whether or not they could be published) and fails when one is not read, the conformance notes and the README block say "library crates", and the library clippy, the semver-check paths and the shared manifest metadata are compared with it
- 公開する crate (release の対象) に `alice-lol-layout` を足して 3 crate にした `alice-lol` の release はこの crate も送る 集合を書くのは `scripts/release_roster.py` の `ROSTER` 1 箇所だけにし、`g7_boundaries.py` は import、`entropy_deps_guard.py` は読んだ公開 member と照合する import できない写し (release.yml の tag と crate の出力 / ci.yml と preflight の `package_integrity.py --member` と lib 専用 clippy の対象 / alice-law-conformance.toml と README・README_JP の「published crates (…)」 / README の crate 表) と、公開する crate の manifest の license・edition・rust-version・authors・repository・homepage・documentation は roster gate が照合し、1 つでも違えば file 名を出して fail、写しが無い・比べるものが無い時も fail `package_integrity.py` は `alice-lol` だけでなく 3 crate を検査する (`alice-lol-macro` もこれまで掛かっていなかった) `g7_boundaries.py` は `alice-lol` 以外の公開 library crate が crate 全体で再公開されていなければ止まる (入口を読めない) `alice-lol-layout` に `LICENSE-Proprietary` と `TRADEMARK_NOTICE` を置き、README の crate 表に行を足した G7 の注記の件数を実測 (exchange 5 / authoring 17 / local 88) に直した
- 破壊的変更 (`conformance/TASK.md` の `reader` の契約): `kind audit` の行が無く `kind machine` / `kind predicate` の行がある law file は規則の Law になった これまでの `reader` はそれを unknown law (exit 2) として扱っていたので不適合になる 移行: `reader` は「Rule laws」の節を実装する (Python は `scripts/law_rules.py`、Rust は `alice_lol::rule_law` を使ってよい) `kind audit` の行がある file の読み方と、監査・研究の Law の識別子は変わらない 版は上げない
- CI: 共有の `scripts/package_integrity.py` と試験を ALICE-Analytics の新しい bytes にし、`.github/shared-files-pin` を ALICE-Law 11df51c5 に移した crates.io の sparse index が 404 を返す (一度も公開されていない) 隣の repo の依存を「公開版なし」として blocked (patch して build) に読む 404 以外の失敗は従来どおり失敗
- 開発時の sibling: `.github/alice-siblings` に ALICE-Sign (8a1b00d) を足した workspace の member の path 依存は optional でも読まれるので、この repository を build するには ALICE-LLM / ALICE-Physics と同じく `../ALICE-Sign` の checkout が要る alice-lol を path で引く下流 (member でない) は feature を有効にしない限り要らない
- CI: `scripts/run_tests.sh` と試験 `scripts/test_run_tests.py` を ALICE-LLM と同じ bytes にし、`.github/shared-files-pin` を ALICE-Law の新しい版に移す 名前 `lib` を library の単体試験として数えるようになったが、この repository は `lib` を名指さないので各段の試験の名前と件数は変わらない 試験 `scripts/test_public_text.py` を ALICE-SDF と同じ版にした (公開する text の検査を pin の checker で走らせ、置いた note link を tree と commit message で検出すること、pin の 3 行目 `config-sha256` が設定を承認することを確かめる、network を使う) `scripts/public_text.sh` と public-text の pin は変えないので検査の結果は変わらない

- 破壊的変更 (文字列を byte で比べる呼び出し側): `emit::to_lol` と `Program::to_lol` は正規形を `semantics(<LOL_GEOMETRY_SEMANTICS_ID の 16 進>, ...)` で包んだ交換の形を書く 従来の出力は `to_lol_unstamped` / `Program::to_lol_unstamped` (byte 単位で同じ) 表示・学習用 data・識別子の入力は正規形を使う (`alice-lol-datagen` の `lol_canonical` と `llm_bench` の表示を移した)
- `alice-lol-macro` `0.3.0` → `0.4.0` (展開が識別子の照合を呼ぶ、0.4.x の `alice-lol` とは組めない) `alice-lol` の要求を `0.3` → `0.4`
- `ParseError` に `kind` field を足した (struct literal で作る呼び出し側は `kind: ParseErrorKind::Syntax` を足す)
- 本体の code (全 member の lib / bins / examples) で `std::collections::HashMap` / `HashSet` の型を使わない (ALICE-Law G13、本体用の clippy の disallowed types、canary に形を 1 つずつ) `print_export` の 2 つの表は alice-sdf の `UnorderedMap` / `UnorderedSet` (反復・`IntoIterator`・`Deref` が無い) (本体以外の crate の API の型が変わる、`Joint` に `PartialOrd` / `Ord` を足した) これで `into_iter()` と generic な `IntoIterator` 経由の反復も止まる
- CI (ALICE-Law G13): 本体の HashMap / HashSet の反復を 1 file だけ読んでいた `scripts/print_export_no_hashmap_iteration.py` と試験を外した 本体の全 file の反復は G10 で足した clippy の禁止 (canary 付き) が止める 動的な証跡は `alice-lol/tests/print_export_determinism.rs` (別 process・RAYON_NUM_THREADS 1 と 3 で STL / 3MF の bytes が等しい) で、hash の反復と thread 数への依存をそれぞれ入れると落ちることを確かめた
- `roblox_export` の OBJ (`node_to_obj_roblox` / `lol_to_obj_roblox`) が alice-sdf の `export_obj_with_stamp` で書き、header の comment に主の識別子と LOL の producer (`alice:producer_semantics_id`) を持つ (ALICE-Law G8、これまで OBJ だけ producer が無かった) `.github/alice-siblings` の ALICE-SDF の pin を `d583867` に上げた 書き出す OBJ の bytes が変わる 試験 `the_obj_header_comment_carries_the_producer` と、読み戻しの loop・file 全体の SHA-256 に OBJ を足した `scripts/sdf_writers.toml` の例外 (`[[open]]`) は無くなり、alice-sdf の数え上げが NeuralSdf::save を含むので `[[outside]]` の 1 行も外した (書き出しは 60 個)
- `alice-lol-datagen` の学習用 JSONL (`Sample::to_jsonl`) は各行の先頭に識別子を 2 つ書く (ALICE-Law G8): `lol_semantics_id` (`lol` / `lol_canonical` の文の意味、`LOL_SEMANTICS_ID`) と `lol_geometry_semantics_id` (`oracle` の内外を判定した幾何の意味、`LOL_GEOMETRY_SEMANTICS_ID`)、どちらも小文字 16 進 行は使う前に並べ替え・抜き出しされるので file の先頭でなく行ごとに持つ 試験 `every_record_carries_the_lol_identifiers`
- 書き出しの識別子の移動の検査 (ALICE-Law G9): STL / 3MF / FBX が主の識別子として書く alice-sdf の mesh の意味を `print_export::LOL_EXPORT_PRIMARY_SEMANTICS_ID` (`alice_sdf::SDF_SEMANTICS_ID` と同じ値、今は `151079595c1e8d8fc661909bac7ea0dde0ba5a8b3ef500019d01c6af64defb69`) として置き、`LOL_EXPORT_STAMP` をそれと `LOL_GEOMETRY_SEMANTICS_ID` から作る `scripts/id_move_check.py` (`scripts/id_move.toml`) が LOL_SEMANTICS_ID / LOL_GEOMETRY_SEMANTICS_ID と並べてこの値を読み、解決した alice-sdf / alice-det-math の版で動いた時に破壊的な版と CHANGELOG の両側の値を要る 公開済みの 0.4.2 には無い識別子なので今は新規として通る (0.4.x の書き出しは識別子を持たなかった)
- CI: `.gitattributes` に `* text=auto eol=lf` を置き、text の file を保存も checkout も全 OS で LF にした (共有 file は ALICE-Law の表と byte で比べるので、Windows の CRLF の checkout ではずれになる) binary と既存の行はそのまま、`git add --renormalize` で commit 済みの中身は変わらない
- 書き出しの識別子 (ALICE-Law G8): `node_to_stl` / `node_to_3mf` / `node_to_fbx` / `node_to_stl_dual_contouring` / `node_to_3mf_dual_contouring` と `roblox` feature の `node_to_fbx_roblox` (`lol_to_*` も同じ経路) が、alice-sdf の `Stamp` で 2 つの識別子を書く 主は alice-sdf の mesh の意味 `151079595c1e8d8fc661909bac7ea0dde0ba5a8b3ef500019d01c6af64defb69`、producer は LOL の幾何の意味 `LOL_GEOMETRY_SEMANTICS_ID` = `d1cbba69a1b33ce7363ac178f16ad0cb062699ff8c9c76af7058c6d006bc8a24` (`print_export::LOL_EXPORT_STAMP`) 書かれる bytes が変わる: 0.4.x (alice-sdf 6.1.0) の file は識別子を持たず、alice-sdf の main の 7.0.0 で書くと主の識別子だけ (STL の header の版 1) だった 0.5.0 では STL の header が版 2 (byte 48..80 に producer)、3MF の model に `alice:producer_semantics_id` の metadata、FBX の `FBXHeaderExtension` に `ProducerSemanticsId` が加わる 読み戻しは `alice_sdf::provenance::read_with_producer` / `check_producer` (別の producer は両方の値を持つ `ProducerMismatch`) LOL はこれらの file を読み込まないので読む側の検査は無い 試験 `alice-lol/tests/export_producer_stamp.rs` (書き出し関数ごとの読み戻しと file 全体の SHA-256、STL は header の byte と `stl_io`、3MF は zip を別に歩いて metadata、FBX は `fbxcel`) のために dev-dependency に `stl_io` と `fbxcel` を足した `alice-lol` の `alice-sdf` の要求を `>=6.1.0, <8` から `>=7.0.0, <8` にした (`Stamp` と `*_with_stamp` は 7.0.0 から、6.x では build できない)
- CI: `scripts/fuzz_runs.py` と試験を ALICE-Zip / ALICE-DetMath / ALICE-SDF と同じ bytes にした (違いは説明文と試験の合成 log の target 名だけで、判定は変わらない)
- CI (ALICE-Law G3): `tools/no-outer-fneg-of-fma` の `expected-src-fma-calls` を src/ の library code の fma 呼び出し数にした (`#[test]` と test の時だけ成り立つ cfg (`cfg(test)` / test を含む `all` / 全枝が test の `any`、`not` は含めない) の下の item と文、test-only の `mod y;` (`y.rs` / `y/mod.rs` / `#[path]`) で読み込む file とその子の file は数えず、別に test-only の数を表示する) LOL は 346 → 323 (test-only 23) IR は library しか含まないので、IR の下限と比べる値が test の呼び出しで水増しされなくなる `scripts/fneg_fma_ir_check.py` は library の source に fma が無いのに IR に fma がある時を失敗にし、library の fma が 0 の時は `tools/fneg-fma-ir-probes/` の probe をその target で compile して期待どおりの判定を確かめる (0 件実行は失敗) tool は独自の workspace なので repository 全体の `cargo fmt -- --check` に入っていなかった wiring-guard job と preflight に tool の format の検査を足した
- `alice-lol` と `alice-lol-ui` の `alice-sdf` の要求を `">=6.1.0, <7"` から `">=6.1.0, <8"` に広げた (下限 6.1.0 は解析的な bound が要るので残す、6.x でも 7 でも build できる)
- `alice-lol` と `alice-world-auditor` の `alice-physics` の要求を `"3.0"` から `">=3.0, <5"` に広げた (alice-physics 4.0.0 の変更は bridge の構築子・GPU bridge の trait・privacy の構築子で、この workspace はどれも使わない 3.1.0 でも 4.0.0 でも build できる)
- `alice-lol` の `alice-llm` (`llm-bridge` feature) の要求を `2` から `>=2, <4` にした ALICE-LLM の main が 3.0.0 になり、sibling を main で取る CI で依存が解決しなくなっていた (optional な依存も解決される) 2.0.1 と 3.0.0 のどちらでも `llm-bridge` 付きの library の試験と文法の試験が通る
- `alice-lol` の `alice-zip` の要求を `0.10` から `>=0.10, <0.12` にした 次の ALICE-Zip 0.11.0 (law の書き出しの識別子などの互換性のない変更) を受け取れるようにする 0.11.0 の branch で alice-lol の library の試験 745 件と alice-zip を使う試験 5 本 (law の識別子の oracle と bit 一致を含む) が通り、`alice-zip` と `alice-det-math` は 1 版ずつ
- `alice-lol-robot` の `alice-kinematics` の要求を `0.2` から `>=0.2, <0.4` にした ALICE-Kinematics の main が 0.3.0 になり、sibling を main で取る CI で依存が解決しなくなっていた 0.2.1 と 0.3.0 のどちらでも `alice-lol-robot` の試験 (全 feature) が通る
- `alice-law-conformance.toml` の適合状況を現行の語彙 (pass / fail-known / unverified / n/a) に書き直した 14 gate すべてを測り直し、pass は証跡の file と、red になることを示した変異 (適用して red、戻して green) を持つものだけにした 結果は pass 4 (G3 G4 G6 G12) / fail-known 6 (G1 G2 G8 G9 G10 G14、場所つき) / unverified 4 (G5 G7 G11 G13、足りないものを note に) / n/a 0 旧い記述の pass 7 (G1 G3 G4 G5 G11 G12 G13) のうち G1 は禁止が既定の powi を使う箇所 (pattern_sdf.rs:5143) があるため fail-known に、G5 G11 G13 は変異で red にできない matrix (G5)・自己試験の未整理 (G11)・1 file に限った検査 (G13) が見つかったため unverified にした 旧い missing 7 (G2 G6 G7 G8 G9 G10 G14) は G6 が pass、G2 G8 G9 G10 G14 が fail-known、G7 が unverified になった (G2 は glam の min/max を使う箇所が 3 つある) feature `physics` は保証の外と宣言した README と README_JP の適合状況の block は ALICE-Law 5de698e で再生成した
- CI: 公開 API の互換性の検査を `.github/workflows/semver-checks.yml` (`scripts/semver_gate.py`、ALICE-Law / ALICE-DB ほかと同一) に置き換えた crates.io の最新の alice-lol を baseline にし、既定・既定なし・全 feature の 3 組で cargo semver-checks を走らせ、互換でない変更を失敗させる 版が公開済みの 0.4.2 と同じ間は次の最小の版 0.4.3 として検査する alice-lol-macro は proc-macro crate で cargo-semver-checks が読めないので対象外 (macro は alice-lol の再公開を通して検査される) 旧 job (security-audit.yml、`--workspace` で結果を問わない informational) は外した
- 文書の印刷用の例のうち export の解像度で解けていない例の一覧 (`doc_programs` の `KNOWN_UNRESOLVED`、減る向きにしか変えない) から 3 件を外した: `LLM_PRINT_PROMPT.md` の 11 番目と `LLM_REFERENCE.md` の 13 番目・16 番目の `lol print` 宣言した program の範囲が alice-sdf の解析的な外接箱で狭くなり、格子が細かくなって解けるようになった (残りは 7 件、新しく解けなくなった例は無い)
- 文書の例の大きさの基準: 0.4.x の文書は 1 単位 = 20 mm と書いていたが、`PrintConfig` の preset (既定・`preview`・`high_quality`・`ultra`) は 1 単位 = 10 mm で書き出していた (文書と code の食い違いは 0.4.x の欠陥) 0.5.0 は文書の大きさを基準にする: 移行した 24 本の例は文書に書かれた大きさ (例: coaster は直径 100 mm・厚さ 5 mm) で書き出され、0.4.x の既定の書き出しの 2 倍の大きさになる 包むだけにした 9 本はもとから mm で書かれていた数を mm として読む (0.4.x の既定では 10 mm / 単位で読まれていた) 基準が動かないよう coaster の書き出しの大きさを試験で固定した (`doc_programs` の `the_coaster_example_is_exported_at_the_size_its_prose_states`、release)
- 文書の LOL の program (`lol print` 33 本 / `lol render` 6 本、`LLM_REFERENCE.md` / `LLM_PRINT_PROMPT.md` / 配布用の package の文書) を単位の宣言で包んだ 1 単位 = 20 mm で書かれていた 24 本は mm に直した (長さを 20 倍、長さの逆数を 20 で割る、角度と個数はそのまま) 直した program の SDF が元の 20 倍の形であることを 52,728 点で確かめた (相対誤差 3.3e-6) すでに mm で書かれていた 9 本 (Gridfinity、SKADIS、硬貨、印刷の手引きの 3 本) は包むだけにした 肉厚と TPMS の表・範囲 (`LLM_PRINT_PROMPT.md` / `LLM_REFERENCE.md`) も mm と 1 mm あたりの頻度に直した `doc_programs` は `lol print` / `lol render` の fence に用途の合う宣言を求め、印刷用の program を `declared_config` で書き出し、造形範囲 (305 × 300 × 305 mm) に入ることを見る
- `alice-lol` と `alice-lol-ui` の `alice-sdf` の要求を `6` から `>=6.1.0, <7` にした 単位の宣言の範囲は `tight_aabb::analytic_aabb` の外接箱で決まり、`PolarRepeat` / `Twist` / `Taper` などを `Bounded` で返すのは 6.1.0 から (6.0.x では区間演算の探索に落ち、±1000 mm の探索の端に届いた形は `ExportError::Units` で書き出せない 文書の印刷用の例でも起きる) 文書の例 3 件を `KNOWN_UNRESOLVED` から外せたのもこの外接箱による
- `alice-lol` の版を 0.5.0 にし、workspace の他の crate (`alice-lol-robot` / `alice-lol-ui` / `alice-lol-datagen`) の要求も 0.5.0 にした 破壊的変更 (cargo-semver-checks 0.50.0 を公開済みの 0.4.1 と比べて 2 件): 監査 Law の `Clause` に `Includes` を足した (`Clause` は閉じた enum) / `ExportStats` に `warnings` を足し `#[non_exhaustive]` にした 検査器が見ない振る舞いの変化: 宣言のある program の `lol_to_*` の倍率と範囲が宣言から決まる、`parse_lol` / `parse_program` は宣言を error にする (`ExportError::Units` の追加は `ExportError` が `#[non_exhaustive]` なので破壊的でない) 0.4 を要求する crate は 0.5 を受け取らないので、利用する側が要求を広げてから公開する
- 0.4.2 の `scripts/docs_lint.py` の項の補足: 公開 text の検査の機器名の class は所有する機材の名前に限る (計算機の platform の名前は含まないので、docs_lint の機器名の正規表現にあった platform の名前は検出の対象から外れた、意図した変更)
- CI: `scripts/clippy_lib_gate.py` の canary を path で判定するようにした (ALICE-SDF / ALICE-Physics / ALICE-LOL で同じ file、repository ごとの library 専用の禁止と canary の形は `scripts/clippy_lib_gate.toml`) これまでは canary の各行に何らかの禁止の診断があれば通したので、同じ行で別の禁止が出ると、消した禁止の行も通っていた (ALICE-SDF で `RandomState::new` の禁止を消しても green だった) 形ごとにその形の path の診断を要求し、どの形にも当たらない診断、2 回以上または 0 回現れる形の文字列、形が 0 件、clippy の exit 0、何も指さない設定の path (clippy の `does not refer to` の警告) で失敗する library 専用の禁止はどれも、それを名指す形を canary に持つ (method の path の打ち間違いは clippy が警告しないため) 表示は「形の数 / 期待した数」 (28 / 28、足した形 12: 形の無かった glam の禁止)
- `.github/alice-siblings` の ALICE-Physics の pin を 5327ea42 (`LicenseRef-Proprietary`) に進め、`deny.toml` から `alice-physics` と `alice-physics-core` の license 例外を外した ALICE-LLM の pin と例外はそのまま
- CI: Security & Hygiene (cargo audit / cargo-deny / cargo-machete / stub-guard / coverage) は ci/** の branch でも走る main だけで走っていたので、依存や `deny.toml` の変更は取り込む前に検査されなかった `changes` job (`scripts/changed_paths.py`、`.github/paths/security-audit.txt`、`.github/alice-siblings` も対象) が実行を決め、`gate` job が飛ばされた job を失敗にする
- 共有 file の pin (`.github/shared-files-pin` / `.github/g11-table-pin`) を ALICE-Law 0e8c14ec に進め、`scripts/id_move_check.py` とその試験を表の目標の bytes にした
- CI (ALICE-Law G11): 共有 file の pin を ALICE-Law 9cb423c9 に上げ、ALICE-Law の `scripts/g11_self_check.py` を pin の revision で wiring-guard job (ubuntu / macOS / Windows) と preflight で走らせる (表・行・共有の写し・自前の写しが目標か・manifest) README の ALICE-Law の節を 9cb423c9 から作り直した 共有の写しの bytes は同じ
- `.github/alice-siblings` の ALICE-Sign の pin を 8a1b00d8 から bb79209e に上げた (ALICE-Identity / ALICE-Channel / ALICE-Sync と同じ alice-sign、`Cargo.lock` の alice-sign と alice-det-math は 1 版ずつ) 挙動の変更なし

### Removed
- `scripts/published_source_check.py` と試験、CI (`registry-consumer` job の step と `checker-tests` job の試験の step) と preflight の step を外した crate を crates.io に公開しないことにしたので、この検査は公開版と比べる対象が 0 件のまま変わらない (比べる対象が無い検査は残さない)

- 破壊的変更: `law_id::LOL_SEMANTICS_BY_DET_MATH` / `semantics_id_for` / `known_semantics_id` と `geometry_id::LOL_GEOMETRY_SEMANTICS_BY_DET_MATH` / `geometry_semantics_id_for` / `known_geometry_semantics_id` (alice-det-math の世代ごとの表) 識別子が呼ぶ関数の pin の fold になったので、世代の表は無い 保存された識別子は `check_lol_semantics` / `check_lol_geometry_semantics` で分類する
- 破壊的変更: workspace の member `alice-lol-humanoid` を外した
- `print_export` からの alice-sdf の `export_stl` / `export_stl_ascii` / `export_3mf` / `export_fbx` の再公開 (破壊的変更) これらは LOL の producer の識別子を書かない (ALICE-Law G8) LOL の書き出しは `node_to_stl` / `node_to_3mf` / `node_to_fbx` (と `lol_to_*`) を使う alice-sdf の形のまま書きたい時は alice-sdf から直接使う 戻らないことを compile_fail の試験 `unstamped_writers_are_not_reexported` が固定する

### Fixed
- 配線ガード (`scripts/wiring_guard.py`): impl の中の `Self::name(` を、その impl の型の `Type::name(` の呼び出しとして数える 以前は `Self` が所有型と一致せず、`Self::` で呼ばれた method とその先の item が未配線と判定され、clippy の `use_self` と両立しなかった 別の型の impl の中の `Self::name(` は、その別の型の method しか配線しない (試験 2 本、型の照合を外す変異で red)
- 取り下げられた `pin-project-lite` 0.2.17 を 0.2.19 に上げた (root・fuzz・clippy-lib-canary の lock)
- `filament_spool_holder` の peg が base から浮いた別の塊になっていた: peg の高さを `base_thickness` (base が z = 0 から始まる前提) から測っていたが、base の `rounded_box` は原点中心 (z ∈ [-t/2, t/2]) なので、1kg 版 (base 5 mm) の peg は base の上面の 2.0 mm 上から始まっていた (`rounded_box` を外寸にした変更の前は base が角丸 3 mm だけ太って重なっていた) peg の底を base の上面から `SPOOL_PEG_OVERLAP` (0.5 mm) だけ base の中に下ろした 試験: peg の軸の上が base の底から peg の上端まで途切れず material で両端の外は air (1kg 200/68/52 と 250g 125/45/30、閉形式)、peg の軸を通る断面が 1 つの塊 peg の高さを元の式に戻すと両方の試験が落ちる
- template の形の継ぎ目と膜を直した (印刷する大きさで、面が接するだけの継ぎ目と厚み 0 の膜は、印刷する部品すべてで 0 件): 面と面が接するだけで止まっていた部品を相手の中まで延ばし、口を板の面でちょうど止めていた切り取りを面の外まで延ばした 部品ごと:
  - `pen_cup`: どの大きさでも口が厚み 0 の膜で閉じていた (場の内外判定と隙間の測定が口を面と読んだ) 口を開けた 底と壁は不変
  - `curtain_rod_bracket`: 棒の穴の両端が場の上で膜で閉じていた 開けた 外形と受けは不変
  - `profile_2020` / `profile_3030` / `profile_extrusion`: 各 T 溝の口が膜で閉じていた 開けた 断面・首・空洞は不変
  - `vesa_mount` / `t_slot_bracket_2020` (座ぐり `counterbore`): 頭の座ぐりの口が板の面で膜になっていた 座ぐりを面の外まで延ばした 座面の深さは不変
  - `phone_stand`: 背板の上で溝の口が膜で閉じていた 開けた 溝の底と外形は不変
  - `tape_dispenser`: 背板の丸めた角が 1.5 mm 下がり、背板と底の継ぎ目の両端の小さな溝が 1.5 mm 浅くなる 他は不変
  - `bolt` / `boss_array` / `cable_grommet` / `sbc_case` / `shower_caddy` / `snap_fit_pair` / `sock_divider` / `spice_rack` / `t_slot_2020` / SKADIS の 7 部品: 面で接していた材料が部品の中で重なるようになった 見た目と外形は変わらない (印刷する大きさで部品の外の場が動いた点 0、内外の入れ替わり 0) `boss_array` / `snap_fit_pair` / `spice_rack` の取り付け部品は土台で切るので、土台からはみ出す引数でも土台の脇に材料は足されない
  - `can_rack`: 重力式の缶ラックとして使える形に作り直した 前は傾いた棚が底から 32.4 mm 突き出して背板と前板を貫き、前の縁は棚の前端より 35 mm 上に浮いていた 今は各段の棚の前端が段の床にあり、前へ傾いて下がり、前端に縁 (30 mm、設計資料の前止め 30-40 mm の下限) が立つ 段の間隔は 缶の直径 + 縁 + 棚の厚み + 5 mm、全高に棚の傾きの上がりを足し、背板に段ごとの投入口 (缶の直径 + 5 mm) を開けた 外箱から出るものは無く、底は平ら `can_rack(2, 66, 10)` は 80 × 414 × 282.9 mm (前は棚が底から出て全高 197.4)・体積 933 cm³ (前 634)、前の縁の上の開口 71.2 mm・背板の投入口 71.0 mm `can_rack(3, 55, 12)` は 69 × 348 × 354.7 mm・体積 992 cm³
  - 解析しない節点 (`tests/data/coplanar_not_analysed.txt` が固定する) を持つ template の呼び出しは 338 中 110 (印刷する大きさの部品には残っていない) 0 件の主張はこの範囲で成り立つ
- `tape_dispenser`: 軸・フード・背板の位置がロールの直径でなく半径から決まっていて、軸の下端が底板に接し、ロールの外周 (外径 150) が底板とフードを貫いていた ロールの中心を底板の上面から `2 + 外径 / 2` の高さに、フードの下面をロールの上端から 2 mm 上に、背板を底板からフードまで立て、軸を背板から片持ちでロールの幅の区間に通すようにした (隙間 2 mm はロールが回る間隔で、印刷で塞がらない最小の穴以上) 前縁の面取り (tear edge) は前はフードより上の空間を切っていて形が無かった フードの前端を 30° で落とし、前面に 1.2 mm の平らな縁を残す (0.4 mm ノズルの 3 周回、刃を 0 まで尖らせると印刷できない) この縁でテープが切れるかは印刷で確かめていない 底板・背板・フードは板の面内の角だけを丸める (前は 12 本の辺を丸め、3 mm の板の縁が半円になっていた) 外形は高さ 160 mm に変わる (前は約 80 mm)
- 上から開けた穴・溝・くぼみを持つ形の外形を、全部の辺を丸めた箱から縦の辺だけを丸めた箱 (`rounded_plate` / `open_shell`) にした 上の辺の丸みが開口と側面の間の壁を削り、壁が仕様より薄くなっていた (同梱の template の実寸で、丸めない同じ形との比較): `led_hub_box` 0.54 / 0.60 → 2.5 / 3.0 mm、`dry_box` 1.11 → 3.0、`battery_18650_holder` 1.27 → 2.5、`token_well` 1.37 → 1.5、`sock_divider` 1.44 → 2.0、`nozzle_holder` 2.34 → 3.0、`kcup_holder` 2.78 → 3.0、`utensil_caddy` 2.83 → 4.0、`cutting_board_rack` 2.69 → 4.0、`pliers_rack` 3.37 → 5.0、`build_plate_rack` 2.28 → 5.0、`cable_clip` 1.13 → 1.9、`razor_holder` 2.89 → 3.0 溝が上面と前後の面を貫く `pliers_rack` / `build_plate_rack` は角の箱にした (どの辺を丸めても開口の面に接し、端の壁か溝の下の床を削るため) 同じ形の `gridfinity_bin`、`toothbrush_holder`、`egg_tray`、`wrap_holder` と、穴を貫く板 `vesa_mount` / `heat_set_array` / `bearing_seat` / `tp_holder` / `shower_caddy` / `clamp_rack` / `monitor_riser` / `headphone_holder` (背板・台板) と `spice_rack` / `phone_dock` の台も同じ作り方にした (`spice_rack` は台の上から開けたくぼみと縁の間が 1.83 → 3.0 mm) (板は面内の角だけを丸め、`corner_radius` は面内の角の半径になる) 見た目の変化: これらの部品は上の縁 (板は面の縁) が丸みでなく角になる 外寸は変わらない 試験: `tests/stdlib_open_outer_is_not_rounded_box.rs` が stdlib の全 template の木を辿り、全部の辺を丸めた箱を面まで切る差 (滑らかな差・和の中の箱・面に接する切り抜きを含む) を拒む
- `alice_lol_ui::frame` の `control-overlap` が scroll する panel の中の操作部品を、panel の外の部品と hit 矩形 (scroll で届く丸ごとの箱) で比べていた: panel の下端の先まで scroll した card が panel の下の操作部品と重なると報告されたが、scroll して見える位置に来ても card は panel の中にあり外の部品には届かない collector (`js/collect.mjs`) は各項目に一番近い scroll する祖先の id `scroller` を渡し (`FrameItem::scroller`、無い report は `None`)、検査は同じ scroller の中の 2 つ (一緒に動く) を hit 矩形で、それ以外の組を各々が見える部分 (描いた矩形) で比べる 試験: `src/frame.rs` の 2 本 (panel の端の先の card と外の部品は重ならない・見える部分が重なれば捕まる・別の scroller も見える部分で比べる / 同じ scroller の 2 つは見えない所で重なっても捕まる、変異「常に hit」「常に描いた矩形」がそれぞれ 1 本 red)、`js/test/fixtures/scroll-sheet.html` (stage の上の一覧の sheet と stage の下の操作の列) を collector で測った report 2 つで `tests/frame_cli.rs` の 1 本 (重なり 0、`scroller` を外すと以前の誤報、card を上の card に重ねると捕まる)、collector の 1 本 (`MIN_TESTS` 10、`scripts/ui_frame_tests.sh` の下限 lib 33 / command 7)
- `skadis_panel`: 角の丸みに `-0` を渡すと (`skadis_panel(21, 9, -0)`)、正規形の文が 1 回目は `rounded_box(…, -0.0)`、それを読んで書き直すと `0.0` になり、`emit` が冪等でなかった 板は `f32::clamp(0.0, ..)` で丸みを範囲に収めていて `-0` を残し、LOL の `rounded_box` の helper は `+0` にしていた 板も helper と同じ規則 (`[0, size/2]`、零は `+0`) にした 文の往復の性質で、形 (SDF の値) は `-0` と `+0` で同じ、幾何の識別子は動かない (template の probe は丸み 5 で、`tests/geometry_id_oracle.rs` は修正の前後で同じ) 試験 `a_negative_zero_corner_radius_emits_a_fixed_point` (`tests/skadis_panel_spec.rs`、`clamp` に戻すと red)、入力は fuzz の seed にも置いた (`fuzz/seeds/fuzz_lol_emit_parity/negative-zero-panel-corner`) stdlib の float の `clamp` はこれで 0 件 (残る 2 件は整数の個数) 角の丸みが `NaN` の時は、これまで `NaN` のまま (`clamp`) だったのが helper と同じく `size/2` になる (`SkadisPanelSpec::validate` を通る経路では `NaN` は断られ、検査しない `skadis_panel_sdf` からだけ届く)
- `LLM_REFERENCE.md` / `LLM_PRINT_PROMPT.md` の `repeat_finite`: 表の行は「Bounded repetition」とだけ書き、千鳥 (SKADIS) と天板の抜き穴の例は格子を角に置く形で、意味 (translate した点を中心に、軸ごとに添字を ±count/2 に切る、偶数 N で N + 1 個) を書いていなかった この読み違いで stdlib の 3 形と印刷の pipeline の板の穴の大半が開いていなかった 意味と、角から `2m + 1` 個を並べる式 (真ん中の複製へ translate して `2m` を渡す) を書き、奇数の count は今の評価器で欠陥 (両端 `±(count/2)·spacing` の複製が半分に切れる) で意味を定め直す途中なので使わないと書いた (偶数の規則は変更の前後で同じ) 千鳥の例は 300 mm の SKADIS の板の 98 穴を置く `lol print` に替え、試験 `tests/repeat_finite_callers.rs` が同じ文字列で 98 穴が全部開き格子の外に複製が無いことを確かめる 同じ試験は src/stdlib の `RepeatFinite` / `repeat_finite(` の呼び出しを数えて表と比べ (足した呼び出しは意図した中心の検査を足すまで通らない、走査 0 件は失敗)、`rack_shelf` と `honeycomb_infill` の中心を確かめる
- **Breaking:** `reinforcement::honeycomb_infill` (出力の形が変わる、parser からは呼ばれないので識別子は動かない): 文書は軸ごとに `2·count + 1` 個の cell を板の厚み (Y) の方向に抜くと書くが、`RepeatFinite` に `count` をそのまま渡して軸ごとに `count + 1` 個 (中心から ±count/2) しか並ばず、`HexPrism` は Z に押し出すので cell が板の面に沿った溝になっていた (100 × 10 × 100 の板で面の 66 % が空洞) `2·count` を渡し、`HexPrism` を X の周りに 90° 回して Y に抜く 試験 `tests/honeycomb_infill_cells.rs`: 7 × 7 の全 cell が厚みの両面まで抜ける、隣り合う cell の間と格子の外は肉、変異 2 (`count` をそのまま、回さない) で red
- **Breaking:** `shelf_divider` (`shelf_divider()` の文で作る形が変わる): 天板の抜き穴がほとんど開いていなかった (`RepeatFinite` が translate を中心に添字を ±count/2 に切るのを「角から n 個」と読み、さらに 2 つの格子の間隔が違って重なる配置だった、意図した中心のうち 127 中 13 だけが空洞) と、穴が Y 軸の円柱で天板 (Z の厚み) を Ø15 の丸穴でなく 15 × 7 の角穴として抜いていた 書かれた意図 (LLM_REFERENCE.md「Large Flat Plate Anti-Warp」: Ø15、pitch 20 = 穴の間 5 mm、縁の肉の枠 15 mm、行の間 √3/2) どおり、Ø15 の丸穴を pitch 20 の三角格子 (1 行おきに 10 ずらす) に並べ、天板を Z に貫き、穴の縁から天板の縁まで 15 mm の枠を残す 穴の数は `MAX_NODE_EXPANSION` で検査する (`ShelfDividerSpec::validate`、`kind = "hex_hole_count"`、寸法が有限でない時は `"shelf_divider_size"`) 試験 `tests/shelf_divider_holes.rs`: 格子の全中心が貫通、穴の径 15 と隣の穴との間の肉、縁の 15 mm の枠 (4 辺)、280 幅の片方、SDF を標本して測った最も薄い肉 5.0 (release) 変異 4 (行の間を pitch に、枠から半径を外す、Y 軸の円柱、1 行おきのずらしを 0) で red 形の違い (`assembled_560x250x120`、280 × 250 × 5 の天板): 前は 15 × 7 の角穴の配置で、意図した 127 の中心のうち 13 だけが空洞、今は Ø15 の丸穴 127 個がすべて天板を貫く
- **Breaking:** LOL の幾何の識別子が `stdlib` の template の形も畳む (`LOL_GEOMETRY_SEMANTICS_PINS` に `stdlib: template trees (canonical text)` の行 `e1d215d4…`、`LOL_GEOMETRY_SEMANTICS_ID` `41c29e6c…` → `42fbfa56…`) これまで識別子が畳んでいた stdlib の形は超越関数を使う 5 つだけで、`shelf_divider()` の形が変わっても識別子が動かず、`semantics(41c29e6c…, shelf_divider())` の文が同じ識別子のまま別の形を作った 新しい行は parser が `stdlib` に渡す呼び出しの全部 (113 の template、引数のある 103 は 2 組の引数、計 216 の文、`geometry_id::STDLIB_TEMPLATE_PROBE_LOL`) を parse し、返る木を正規形の文に書いて hash する `alice_sdf::eval` を呼ばないので、alice-sdf の距離の評価や alice-det-math の関数の変化では動かず (それらは関数の pin と超越関数の行が畳む)、template の作る木 (構造・既定の引数・寸法) と `SdfNode` の型が変わった時に動く 試験 `tests/stdlib_template_probe_coverage.rs` は `runtime_parser.rs` の分岐 (頭の `{` と対の `}` までの本体) を数え、probe の無い分岐・分岐の無い probe・引数のある template の probe が 2 でない・数えた分岐が 100 未満・分岐の外の `stdlib::` を失敗にする 識別子は probe の一覧の digest なので、probe を足す・直すだけで template の形が同じでも動く `41c29e6c…` は bit が再現しない (`shelf_divider()` の木が違う) ので `PREVIOUS_LOL_GEOMETRY_SEMANTICS_IDS` に入れない (試験 `the_previous_geometry_id_does_not_reproduce_the_shelf_divider`) 識別子を入力に持つ試験の値 (書き出しの golden、program の Law の参照の bytes と law id) を記録し直した
- stdlib の上が開いた容器 18 種 (`esp32_enclosure` / `sbc_case` / `outdoor_enclosure` / `soap_tray` / `pill_organizer` / `sd_card_holder` / `makeup_organizer` / `card_tray` / `swatch_holder` / `wrench_holder` / `sink_caddy` / `hairdryer_holder` / `drill_bit_holder` / `cutlery_tray` / `chopstick_holder` / `driver_rack` / `hex_key_holder` / `bag_clip_org`): `rounded_box` を外寸の半分にした変更で、角丸の半径が壁より大きい外形が縁と角の壁を削っていた (例 `sd_card_holder(5, 5, 15)` で壁 0.0004 mm、`esp32_enclosure(45, 18, 12)` で 0.13 mm) 外形を `open_shell` (縦の辺だけを丸め、縁と底は平ら、半径は壁厚まで) に変えた 半径が壁以下なら角の壁は側壁の厚さ以上 (半径が壁より大きいと角の壁は `r - √2 (r - wall)`)
- stdlib の板 (`pixhawk_mount` / `arduino_mount_plate` / `sbc_mount_plate` / `caliper_holder` の背板 / `magnetic_strip` / `wall_hook` の背板): 12 本の辺を全部丸めていたので、厚みの半分を超える半径で板の縁が刃のように細った 板の厚みの軸に平行な辺だけを丸める `rounded_plate` に変えた
- `caliper_holder` / `wall_hook`: 取付穴が Y 軸の cylinder で、Z 方向に薄い背板の中を溝として通っていた (縁まで 0.25 mm、皮 0.75 mm) 厚みの軸 (Z) の cylinder に直した
- `esp32_enclosure`: USB の開口の上に残る縁が壁厚より薄い時は、開口を縁まで抜く (`esp32_enclosure(45, 18, 12)` で 0.5 mm の梁が残っていた)
- `pixhawk_mount`: damper の pocket を、板の縁までの壁と M3 穴までの壁が等しくなる位置 `c = (E + √2 h + r_h) / (1 + √2)` に置く (margin の半分に置いて縁まで 1.0 mm だった、今は両方 1.37 mm)
- 試験 `tests/analytic_stdlib_walls.rs`: 同梱 template の引数で 25 形を実寸で mesh にし、全体の最小肉厚 (−∇d で測る) が仕様の壁厚以上 (release で実行、`release-profile.yml`) 5 種の修正をそれぞれ戻すと red
- stdlib `mug(dia, height)`: くぼみを円筒の軸 (Y) に沿って置く (底 3 mm、上端は貫通、側壁は全周 3 mm) これまでは Z 方向にずらしていて側壁が片側 1.5 mm、底と縁に約 0.5 mm の板が残っていた 試験 `tests/analytic_mug.rs`
- stdlib `drawer_organizer()`: 仕切りを slot の間だけに置く (種類の境目で 2 枚分足して、最後の slot が外壁を突き抜けていた) 試験 `tests/analytic_drawer.rs` (外寸・底・全ての壁が仕様以上)
- stdlib `tape_dispenser`: 底板を y = 0 .. wall_thickness に置く (中心が y = 0 で、背板・覆いとの隙間を角丸の太りが埋めていた)
- `scripts/grid_teeth_check.sh` の変異 M3 の anchor を現在の lexer に合わせた (`ParseError` に `kind` が増えて当たらなくなり、10-26 から週次の check が M3 で止まって M4 / M5 も走っていなかった)
- CI (security-audit.yml / preflight): 情報のための todo! / TODO の一覧を `head -n 50 <<< "$hits"` で出す 以前の `echo "$hits" | head -50` は `set -o pipefail` の下で、一覧が 50 行を超えると head が先に閉じて echo が SIGPIPE になり、informational の step が時々失敗していた
- 規則の Law の語の区切りを TASK.md どおり空白と tab だけにした: 第 2 実装 (`scripts/law_rules.py`) は Unicode の空白 (no-break space など) も区切り・端の空白として扱っており (`str.split()` / `str.strip()` / 正規表現の `\s`)、Rust の reader と答えが割れていた (`kind statute` の後の no-break space、`title` などの keyword の後の no-break space) 版・差分・statute・contract の Rust 側も `split_whitespace` を使っていた 両側とも 1 つの tokenizer (`fields` / `_words`) にし、差分の key は語を空白 1 つで繋いだ形で比べる Python の statute は字下げした `title` 行から字下げごと切り出していた (識別子が Rust と割れた) 400 桁の整数の入力で Python が OverflowError を出していた (int は float に変える前に比べる) `scripts/src_gap_check.py` は `#[ignore = "src gap: …"]` が複数行に分かれると見つけず、属性の外の `src gap` の文字列も通していた 時間で上限を切っていた線形の試験は件数を倍にした時の比で判定する (遅い runner で落ちない)
- `RuleSet::from_files` が差分の版の `supersedes` を読む時に table の semantics と照合していたので、predicate (と machine) の差分の版を持つ rule set が読めなかった 照合は差分を解決する時にその版の semantics で行う
- byte layout の Law: 固定の宣言の識別子を literal で固定し、識別子が `LAYOUT_SEMANTICS_ID` とともに動くことを試験する (識別子から layout の意味論を外す変更が試験を通っていた) 既定の `Budget::for_input` が decode した値を 64 MiB で止めることを試験する `scripts/id_move.toml` に `alice_lol::layout::LAYOUT_SEMANTICS_ID` を足し、破壊的な版でしか動かない識別子として扱う
- 規則の Law の式の読み手: `or` / `and` / `not` が真偽値でない operand を左右どちらでも拒むこと、`++` が片側だけ bytes でない operand を拒むことを、それぞれの message で試験する (他の検査の失敗で隠れていた) 括弧の group が `and` の結合より先に効くことも試験する 字句の読み取りは入力の byte 数を上限とする step 数で回し、1 byte も読まない step があれば止まって error にする (無限 loop と出力の無限増加の代わりに、字句の数も入力の byte 数を超えない) 振る舞いは変わらない release_roster.py は `.github/paths/semver-checks.txt` にも公開する crate の `src/**` と `Cargo.toml` を要求する (alice-lol は alice-lol-layout を crate 全体で再公開するので、その変更は公開 API の変更)

- `alice-lol` と `alice-world-auditor` の `physics` の依存先を `../../ALICE-Physics/crates/alice-physics` (Physics 側の互換 package) に変えた Physics の repo の root が package `alice-physics-core` になったので、旧い path では `alice-physics` を解決できず、下流で `alice-lol` を path で上書きしても使われずに crates.io の旧い `alice-lol` が入っていた `.github/alice-siblings` の Physics の pin を 33e09ee1 に進め、`scripts/alice_siblings_check.py` と `scripts/release_siblings.py` が隣の repo の中の package を指す path を、その repo への依存として読むようにした (試験を追加、共有 file は ALICE-Analytics と同じ中身、shared-files の pin を ALICE-Law f28d743 に移した) `scripts/package_integrity.py` (共有 file) も隣の repo の中の package を指す path をその repo の sibling として読む (旧い版では registry-consumer の job が physics の path を「sibling でも workspace の package でもない」として失敗にしていた) `[workspace.dependencies]` から継承した path はそこに書かれた形 (workspace の root からの相対) で判定する `scripts/preflight.sh --quick` に、registry-consumer の job のうち依存の分類だけを行う step (`package_integrity.py --member alice-lol --patches`、build はしない) を足した `deny.toml` に `alice-physics-core` の license 例外を `alice-physics` と同じ範囲で足した
- 決定論: 本体の glam ベクトルの min / max / min_element / max_element (8 箇所、roblox_export の外形寸法、print_export の格子と余白、mount の peg 半径) を `det_vec` の lane ごとの Law helper に通した ±0 の組で x86_64 と aarch64 の結果が揃う 形状の digest と識別子は変わらない
- 決定論: 本体の `powi` (pattern_sdf の段の半径、alice-lol-ui の間隔) を `alice_det_math::powi` (掛け算の順序が固定) に置き換えた 段の半径は指数が 0 以上で値は変わらない alice-lol-ui の `golden_ratio_step` / `Theme::spacing` / `Theme::radius` は n <= -2 で逆数を先に取る順 ((1 / x)^|n|) になり、以前の `f32::powi` (x^|n| の後に逆数) から最大 25 ulp 動く (n が -40..40 の 81 値中 39 値) 形状の digest と識別子は動かない jewelry_stand / skadis_peg_compat の node と Theme の段の値を golden で固定した test と example の `powi` / `hypot` は正確な掛け算と `sqrt` に書き換えた
- `scripts/fneg_fma_ir_check.py`: `CARGO_TARGET_DIR` が無い時、作ったばかりの一時 directory に `cargo clean` を掛けて 失敗していた (cargo は `CACHEDIR.TAG` の無い directory の clean を拒否する) clean は共有の target directory の時だけにした `CARGO_TARGET_DIR` を外した fixture crate で走らせる試験を `scripts/test_fneg_fma_ir_check.py` に足した (旧版では失敗する)
- CI: 9 本の試験 (`scripts/test_wiring_guard.py` / `test_root_artifacts.py` / `test_docs_lint.py` / `test_g2_sites.py` / `test_history_free_tests.py` / `test_lock_single_version.py` / `test_reader_tokens_check.py` / `test_src_gap_check.py` / `test_readme_sync.py`) が `tempfile.mkdtemp` の fixture を消さずに残していた 1 回の実行で合わせて 300 件余り その module の試験が終わる時に消す (`TemporaryDirectory` と `unittest.addModuleCleanup`)、一時 directory を分けて実行して残りが 0 件

## [0.4.2] - 2026-10-15

### Added

- CI: 公開する text の検査 (`.github/workflows/public-text.yml`、`scripts/public_text.sh`) ALICE-Law の検査器 `scripts/public_text_check.py` を `.github/public-text-pin` の revision で取得し、SHA-256 が一致しなければ止まる 全 tracked file の path と本文を読み、続けて送られた commit の message・追加行・追加 path を読む 比べる対象が無い・pin の形が違う・base が commit でない時は exit 2 で失敗する 試験 `scripts/test_public_text.py` (network を使わない部分)、preflight でも走る
- 印刷用の program が export の解像度で解けているかの検査 (`alice-lol/tests/doc_programs.rs`): export を既定の解像度 R と 1.5R で作り、Euler 標数と分かれた殻の数が同じなら解けているとする (格子より薄い壁や支柱は解像度で形が変わる) oracle: 球と箱は解ける / 既定の箱 ±2 (128 で cell 0.031) で厚さ 0.03 の殻 (`onion(0.015, sphere(1.0))`) は解けない (128 で Euler 標数 −2036・殻 21、192 で 4・2) / 厚さ 0.06 (`onion(0.03, …)`) は解ける 文書の印刷用の例 33 個のうち 10 個 (`onion` / `*_infill` の構造の例) は解けておらず、一覧に固定して警告として出す 一覧に無い例が解けなくなる・一覧の例が解けるようになる、のどちらでも失敗する (例は parameter か解像度の方針で直し、検査は弱めない) 2 回の export で release の実行時間は約 15 秒から約 210 秒になる
- 文書に載っている LOL の program を取り出して走らせる試験 `alice-lol/tests/doc_programs.rs` 追跡されている `*.md` (CHANGELOG を除く) の fence のうち info string が `lol print` / `lol render` / `lol fragment` のものを読む `print` は parse でき、有界な立体 1 つで (内側の点があり、外側だけで囲める箱がある)、`print_export::node_to_mesh` が既定の解像度で閉じた mesh (境界 edge 0 / 非多様体 edge 0) を 100 万三角形以下で出す `render` は parse できる `print` / `render` は `//` の comment を持たない `llm-bridge` 付きでは文法 (`lol.gbnf`) が受理することも見る `fragment` (数の代わりに名前を使う雛形など) は走らせない 1 件も比べなければ失敗する export の検査は debug build では数分かかるので test matrix では ignore し、CI の `doc-programs` job (ubuntu、release、`scripts/cargo_test_nonzero.sh`) と `scripts/preflight.sh` で走らせる 取り出し・parse・文法の検査は全 OS の test で走る 印の無い fence で最初の呼び出しが construct の名前のものは警告 (次の変更で失敗にする) 単位と印刷可能性 (肉厚・大きさ・overhang) はまだ言語の定義に無いので見ない

### Changed

- `scripts/docs_lint.py` は語の一覧 (作業の進め方の語の正規表現と、SHA-256 で持つ非公開の名前) を持たなくなった どちらも公開 text の検査 (ALICE-Law の検査器) が検出する (docs_lint の試験が検出を求めていた語の入力 32 件をすべて検出し、非公開の名前の hash はすべて検査器も持ち、句・日本語の助詞に続く名前・file path・hyphen を含む名前の照合が同じになることを確かめた) ので、一覧を 2 箇所に置かない docs_lint に残るのは CHANGELOG の構造と README の例と doctest の一致
- 文法 `alice-lol/lol.gbnf` (と配布用の写し) を言語の定義から生成するようにした 定義は `alice-lol/language/constructs.toml` (construct 1 つにつき 1 行: 名前と、それを受け付ける文法の rule) と `alice-lol/language/lol.gbnf.in` (説明と固定の rule、名前の一覧の場所を `@names <rule>@` で示す)、生成は `python3 scripts/gen_gbnf.py` (書く先は正典と、追跡されている他の `lol.gbnf` すべて)、`--check` が生成結果と 2 つの file を比べる 行が 0 件・名前の重複・場所の無い rule・行の無い場所・template の `intent_*` rule が行と違う名前を綴る時は失敗する 検査器の試験 `scripts/test_gen_gbnf.py` CI (wiring-guard job) と preflight で走る 文法そのものは変わっていない (alice-llm の `parse_gbnf` で読んだ `Grammar` が変更前と等しい) 名前の一覧の配置は 1 行 1 名に揃えた
- `alice-lol` の版を 0.4.2 にし、workspace の他の crate の要求も 0.4.2 にした (公開済みの 0.4.1 と src が違う、足したのは公開 API の追加だけ)
- 依存の alice-det-math を 0.5.1 にした (`Cargo.lock` と `fuzz/Cargo.lock`、要求は `0.5` のまま) 識別子は版ごとの表の 0.5.1 の行 (`LOL_SEMANTICS_ID` = `d81c2cbb…`、`LOL_GEOMETRY_SEMANTICS_ID` = `d1cbba69…`) になる 角度の oracle の表 (`angle.rs`) が固定する alice-det-math の版を 0.5.1 に上げた 0.5.1 で測り直して全行が 0.5.0 と同じ (0.5.1 は関数の追加のみ)
- CI: build した library と実行形式を tracked にしない検査 (`scripts/tracked_binaries.py`) を追加 例外は `.github/tracked-binaries.txt` に理由付きで書いた path だけ、読めない file と走査 0 件でも失敗する CI と preflight で走る

### Fixed

- `SPEC.md` の roadmap の 1 行を一般的な書き方にした
- 文法の監査 Law の値 (`lawvalue`) が英数字と `.+-` しか受理せず、`parse_law` が読む `f32::sin` のような method の path や `_` を含む値を拒否していた (文法と parser の食い違い) `#` (parser が comment の始まりとして読む) と `"` を除く印字可能な ASCII を受理するようにした 文法と parser の両方が受理することを試験で確かめ (`alice-lol/tests/lol_gbnf_test.rs`)、旧い範囲に戻すと試験が失敗することを確かめた
- 文書の LOL の program の誤り: `LLM_REFERENCE.md` の歯車は subtract の被演算子が逆で何も残らなかった (歯を円板の縁に足す形にした) / `LLM_PRINT_PROMPT.md` の drone motor mount と resin figurine は `subtract` に被演算子を 3 つ渡していた (`subtract` は 2 つ、入れ子にした) / 印刷の手引き (`print-guide.md`) の bracket は `lattice_infill` に引数を 2 つしか渡していなかった (4 つ) / figurine の殻 0.015 は export の格子で解けず mesh が数百の断片になっていた (0.03 にした) / 1 つの fence に 3 つ・2 つの program を置いていた箇所を分けた / 数の代わりに名前を使う雛形の fence を `lol fragment` にした
- `LLM_PRINT_PROMPT.md` の Step 4 が program に `//` の comment header を付けるよう指示していたが、生成に使う文法は comment を受理しない 設計の判断は program の前に文章で書くようにし、例の comment を文章に移した
- mesh の修復の説明が古かった (`MeshRepair::repair_all(epsilon=1e-3)` を毎回掛けると書いていた) 実際の修復 (同じ位置の頂点の統合、閉じた mesh には破壊的な修復を掛けない、掛けるのは開いた edge が増えず位相が変わらない時だけ) に合わせた
- 「解像度 192 以下なら 100 万三角形に収まる」を三角形の数の規則に改めた 文書の印刷用の例 33 個を測ると、既定の 128 では最大 0.72M だが 192 で 5 個、256 で 9 個が 100 万を超える (lattice / infill の部品)
- `conformance/controls.sh` が参照実装を `$PYTHON` でなく `python3` で起動していた 先頭で mpmath の有無を確かめるのは `$PYTHON` なので、手元で `PYTHON` に仮想環境を渡し `python3` に mpmath が無いと、mpmath を使う Law で参照実装が import error で落ち、「全 vector が通るはず」の control 3 本 (`unchanged` / `ref_bug_6_pow_r3` / `ref_bug_8_sqrt_cubed`) が失敗していた (CI は `python3` が mpmath 入りなので通っていた) 「失敗するはず」の control も落ちた分が失敗に数えられており、歯があるかが見えていなかった 直した後は同じ環境で 17 本すべてが期待どおり (`ref_bug_1_drag_factor` の失敗は 80 件から 43 件になった)
- `LOL_SEMANTICS_ID` が alice-det-math の版に追従していなかった `LOL_SEMANTICS_PINS` の最初の pin は解決された alice-det-math の `SEMANTICS_ID` なので、alice-det-math 0.5.1 (`max` / `min` を追加し識別子が `135c407d…` → `85e08846…`) を解決すると pin の fold は `d81c2cbb…` に動くのに、定数は `403359f6…` のままで、`fold_semantics_pins(LOL_SEMANTICS_PINS) == LOL_SEMANTICS_ID` の oracle が失敗していた alice-det-math の世代ごとの表 `LOL_SEMANTICS_BY_DET_MATH` (0.5.0 → `403359f6…`、0.5.1 → `d81c2cbb…`) を置き、`LOL_SEMANTICS_ID` は build した alice-det-math の行にした (表に行が無い alice-det-math では compile 時に止まる) 前の世代で作った識別子は `known_semantics_id` で見分けられる 試験 `alice-lol/tests/semantics_id_per_det_math.rs` (各行がその alice-det-math の下での pin の fold であることを、版を変えずに 1 回の build で確かめる) 旧世代の識別子と記録値を固定する試験は、記録した時の alice-det-math (0.5.0) の下で比べるようにした 幾何の識別子 `LOL_GEOMETRY_SEMANTICS_ID` も同じ理由で同じ形にした (`LOL_GEOMETRY_SEMANTICS_BY_DET_MATH`、0.5.0 → `251e73bf…`、0.5.1 → `d1cbba69…`、`known_geometry_semantics_id`、試験 `alice-lol/tests/geometry_semantics_per_det_math.rs`) alice-det-math 0.5.0 と 0.5.1 のどちらを解決しても識別子の試験が通る

## [0.4.1] - 2026-10-14

### Added

- `ResearchLaw::law_id(&semantics_id)` と `law_id::RESEARCH_LAW_KIND` (`lol.law.research/v1`): 研究 Law の識別子 これまで識別子を持つのは監査 Law だけだった 主張 (名前、式の木、出力と入力とその単位の文字列、parameter の値、入力ごとの有効範囲) と算術の世代から決まり、空白と余分な括弧では変わらず、項の順序・括り方・数値の bit で変わる 観測・残差・来歴・oracle の case・parameter の不確かさは含めない (評価が不確かさを読まないことを試験で固定し、読むようになれば試験が失敗する) 単位の文字列は書いた通りに比べる 既存の識別子 (`LOL_SEMANTICS_ID`、監査 Law の識別子) は変わらない 試験 `alice-lol/tests/research_law_id_oracle.rs` (仕様から組み立てた期待値と記録した値を、理想気体の Law とすべての node の種類を使う Law の 2 つで)、例 `law_id_demo`
- `docs/LOL_CONJUGATION_GLOSSARY.md`: `lol` を動詞として活用した時の各活用形が、この crate 自身の適合状態 (`alice-law-conformance.toml` の G1-G14) のどの段階を指すかの用語集 未然・連用・終止・連体・仮定・命令の 6 形 + 受身・可能、派生形 (サ変・使役・継続・完了強調) と英語側の活用 (lol/lols/lolled/lolling、lol'd は非正典) を含む README / README_JP には要約と本章への link のみを追加
- G13 (no-unspecified-order) の証跡 2 点を追加し `alice-law-conformance.toml` の `[G13]` を pass に: `scripts/print_export_no_hashmap_iteration.py` (`print_export.rs` の `HashMap`/`HashSet` 型そのものが固定した import 行 + 2 行の宣言以外に一度も出ない、かつその 2 local (`id`/`edges`) への参照は全て lookup method の許可一覧のみ、という 2 条件を file 全体で検査、未型付け宣言・full path・type alias・struct field・参照渡し・`use ... as` 別名 import・二重 import など 11 種の迂回形を red にすることを self test で固定、他 crate の API 経由で来る HashMap はこの textual 検査の原理的な死角で `tests/print_export_determinism.rs` が backstop と明記) と `tests/print_export_determinism.rs` + `examples/print_export_probe.rs` (同一 scene を別 process・別 `RAYON_NUM_THREADS` で export し STL/3MF が byte 一致することを検査、頂点順が変わる変異は indexed な 3MF にだけ現れ非 indexed な STL には現れない) いずれも、反復に書き換える変異で手動検証済み (red になることを確認し元に戻した)

### Changed

- `alice-lol` の版を 0.4.1 にし、workspace の他の crate (`alice-lol-humanoid` / `alice-lol-robot` / `alice-lol-ui` / `alice-lol-datagen`) の要求も 0.4.1 にした 公開済みの 0.4.0 と src が違う (`ResearchLaw::law_id` を足した) ので、要求 0.4 のままでは公開版の 0.4.0 に解決され、`scripts/published_source_check.py` が失敗する 足したのは公開 API の追加だけ
- ルート直下に追跡されていた mesh の書き出し 4 file (`crown.obj` / `royal_crown.obj` / `gem.fbx` / `shield.fbx`、どこからも読まれていない) を削除した 書き出す example (`royal_crown` / `roblox_accessory` / `alice_coaster` / `print_export`) はカレントディレクトリに書いていたので、出力先を第 1 引数の directory、無ければ system の一時 directory の下 (`alice_lol_<example>`) にした `verify_customizers` の `/tmp` 決め打ちも system の一時 directory にした `scripts/root_artifacts.py` (試験 `scripts/test_root_artifacts.py`) がルート直下に追跡された `*.obj` / `*.fbx` / `*.stl` / `*.3mf` を失敗にし、追跡された file を 1 つも読めなければ失敗する CI (docs job) と preflight で走る

### Fixed

- `release.yml`: tag の `cargo publish --dry-run` が「failed to load manifest」で失敗していた (`alice-lol-macro-v0.3.0` の run) cargo は publish の前に workspace の全 member の manifest を読み、member は隣の repository に path で依存する (`../../ALICE-SDF` ほか) が、release.yml は隣を 1 つも checkout していなかった (「dry-run に隣は要らない」という comment は誤り) 隣はそれぞれ、その commit の `Cargo.lock` にある版の tag (`v<版>` か `<package>-v<版>`) を checkout する (`scripts/release_siblings.py`、隣の main ではない) 続けて `cargo metadata --locked` で lock と checkout した版が合うことを見る 隣が 0 件・lock に無い・tag が無い時は失敗する tag を決める script は checkout した tag でなく workflow 自身の commit から取る (script より前に作った tag にも効くように) `workflow_dispatch` に `ref` (tag がまだ無い commit で試す、SHA は 40 桁で渡す) と `release` (false なら GitHub Release を作らない、`ref` を渡した時と、tag が無いか checkout した commit と違う時も作らない) tag の input は shell に埋め込まず `env` で渡す を足した `release_siblings.py` の offline の検査と試験は CI (docs job) と `scripts/preflight.sh` でも走る

## [0.4.0] - 2026-10-13

`alice-lol-macro` 0.3.0 と同時に公開する (公開の順は macro 0.3.0 → `alice-lol` 0.4.0)

**破壊的変更の一覧 (0.3.0 から)**

詳細と移行は各節

#### ライセンス

- 0.4.0 (と `alice-lol-macro` 0.3.0) から **Apache-2.0** のみ 0.3.x 以前 (`alice-lol` 0.3.0、`alice-lol-macro` 0.2.0) は MIT OR Apache-2.0 で公開しており、その版の条件は変わらない
- workspace の他の crate (`alice-lol-humanoid` / `alice-lol-robot` / `alice-lol-ui` / `alice-lol-datagen` / `alice-world-auditor-types`) も Apache-2.0 `alice-world-auditor` は AGPL-3.0-or-later OR LicenseRef-Commercial のまま
- 0.4.0 で公開するのは `alice-lol-macro` 0.3.0 と `alice-lol` 0.4.0 だけ workspace の他の crate (`alice-lol-humanoid` / `alice-lol-ui` / `alice-lol-robot` / `alice-world-auditor` / `alice-world-auditor-types`) は `publish = false` (公開したことがなく、workspace ごとの公開で誤って出ないように) `scripts/release_roster.py` が公開できる crate の集合を `alice-lol-macro` と `alice-lol` にちょうど一致させる (増えても減っても fail し、crate 名を出す)
- `LICENSE-MIT` を削除し、`NOTICE` と `TRADEMARK_NOTICE` を置いた 公開する crate は package に `LICENSE-APACHE` / `NOTICE` / `TRADEMARK_NOTICE` を含む
- `skills/lol-sdf/LICENSE` を root の `LICENSE-APACHE` / `NOTICE` を指す text に置き換えた
- `scripts/license_check.py`: 各 crate の `license` の値、旧 license の名前の `LICENSE-*` の file が無いこと、tracked file の全行に旧 license の名前 (語として、大文字小文字を問わない、`-` や `_` で続いても語) か許諾文の書き出しが無いこと (当たる行は `ALLOWED` に file・行全体の SHA-256・理由で 1 行ずつ書く 0.4.0 より前の版の条件と依存 crate の license だけ、どの行にも当たらない項と読めた行が 0 の時も fail)、公開する crate の 3 file が root と同じ byte であること、`--package` で package の一覧に 3 file があることを検査する (読めた crate や file が 0 件なら fail、ci.yml の `wiring-guard` / `registry-consumer` job と preflight) `scripts/test_license_check.py` (15 本) が歯を確かめる

#### 公開 API

- `Law::hard` は `Result<Self, NotProvable>` を返す (証明も反例も持たない法則に `Priority::Hard` を名乗らせない)
- `Violation` に field `evidence` を追加 (struct literal で組む呼び出し側は field の追加)
- `LawSet` の convenience 4 つは `name` の後に `weight: f32` を取り、`Priority::Soft` で積む (0.3.0 は `Hard`):
  - `stress(name, node, load_points, min_thickness_factor)` → `stress(name, weight, node, load_points, min_thickness_factor)`
  - `thermal(name, node, heat_sources, search_radius, min_surface_ratio)` → `thermal(name, weight, node, heat_sources, search_radius, min_surface_ratio)`
  - `continuity(name, node, seed_point)` → `continuity(name, weight, node, seed_point)`
  - `volume_conservation(name, before, after, relative_tolerance)` → `volume_conservation(name, weight, before, after, relative_tolerance)`
  - `contact` は `Hard` のまま (`gradient_bound` / `reachable` は 0.4.0 で足したもので、`Hard` で積む)
- `Constraint` に variant `GradientBound` / `Reachable` (`Continuity` の後) と `ThermalField` (末尾) を追加 `VolumeConservation` の discriminant は 7 → 9 になる (variant の並び順や番号に依る扱いは対応しなくなる `Constraint` は `Serialize` を持たないので直列化の互換には関わらない)
- `LawReport` に field `unresolved` を追加し、`all_passed()` は「違反なし かつ 判定不能なし」 判定不能を合格として返さない
- 法則検証器は場の値を距離として使わない (`MinThickness` / `Stress` / `NonOverlap` / `Containment` / `Contact` は三値判定、Lipschitz の包囲で証明する)
- pattern registry の改名: `CertificationSource::BambooSimulation` → `SimulationOnly`、`LolPattern` の印刷系の正典の種類を表す field (旧名は別 crate の名前を前に付けていた) → `canonical_kind` (値の意味も変わる)
- `EmitError` に `NonFinite` を追加し、`EmitError` / `ExportError` / `LawFileError` / `BridgeError` を `#[non_exhaustive]` にした (外の crate の `match` は `_` の腕が要る 次に variant を足す時は破壊的変更にならない)
- `limits` module を追加: `MAX_STDLIB_COUNT` / `MAX_SKADIS_PANEL_MM` (`runtime_parser` から re-export、既存の import path は変わらない) に加え、`MAX_NODE_EXPANSION` (eager に `SdfNode` を複製して確保する箇所の総数上限) と `MIN_PITCH_MM` (pitch/spacing 引数の下限、度数でなく幾何的な根拠: 市販 FDM の解像度より十分小さい) / 整数個数の検査 helper `checked_product` と `ResourceLimitError { kind, limit, requested }` / float 値の検査 helper `checked_positive_finite` / `checked_bounded` と `FloatLimitError { kind, limit, value, unit }` (`value` は検査した `f32` をそのまま持つ、整数単位へ変換すると `NaN` と負値が同じ `requested=0` になり区別できなかったため)
- `GridfinitySpec::validate()` と `try_gridfinity_bin` を追加 (untrusted な値を確保の前に検査し、決してパニックしない fallible な入口) / `SpecError` (`#[non_exhaustive]`、`ResourceLimit(ResourceLimitError)` / `FloatLimit(FloatLimitError)` を包む)
- `skadis_sdf::try_skadis_panel_sdf` を追加
- `ShelfDividerSpec::validate()` と `try_shelf_divider` を追加
- `EmitError` に `NonUnitRotation` を追加し (単位長でない quaternion の `Rotate` を書かない)、`EmitError` は `Eq` を derive しなくなった (`f32` の field を持つため)

#### 挙動

- LOL の数は有限: 桁あふれの literal (`1e39` ほか、f32 で ±∞ になるもの) は parse error になる (0.3.0 は ±∞ として読んでいた) `to_lol` は NaN / ±∞ を書かず `EmitError::NonFinite` を返す
- `skadis_panel` の一辺は 0 より大きくなければならない (0.3.0 は負の一辺から負の寸法の板を作っていた)
- **破壊的変更:** `gridfinity_bin` / `gridfinity_bin_ex`: `dividers` の積 (cols × rows) が `limits::MAX_NODE_EXPANSION` (10,000) を超える `spec` は、`.lol` text 経由を含めて parse error / パニックになる (`.lol` text は各軸を個別に `MAX_STDLIB_COUNT` (1024) まで検査していたが積は検査しておらず、`gridfinity_bin_ex(1,1,1,101,100,0,0)` (10,100 個、各軸は上限内) は 0.3.0 では受理していた、実測 ~6.2MB) 10,000 の根拠: `dividers` は 1 bin cell (`GRID_UNIT` 42mm) 内の仕切りの数で、100 個 / 軸ともなれば壁厚より細い仕切り間隔になり実際には印刷できない形状のため、物理的に正当な要求を拒む側の margin ではない `.lol` text は `gridfinity_bin_ex` の parser 側を infallible な `gridfinity_bin` から fallible な `try_gridfinity_bin` 呼出に変更して対応 (積が検査されないまま infallible builder に届く経路が実際に残っていた、`scripts/parser_no_direct_validating_builders.py` で以後の再発を検査) untrusted な入力は `try_gridfinity_bin` を使うこと
- **破壊的変更:** `skadis_panel_sdf`: `size` が 0 以下 / `NaN` / `±∞` / `MAX_SKADIS_PANEL_MM` を超える finite 値の時、コネクタ穴を並べる内部 loop に入る前に検査してパニックする (0.3.0 はコネクタ穴の loop が `NaN` で終端せず、`±∞` や過大な finite 値では終端まで膨大な回数かかるハングになっていた、負の一辺は別途 panic していた) `.lol` text はこの pub fn を直接は呼ばず `runtime_parser.rs` の parser call site が `try_skadis_panel_sdf` 経由になった (旧 `skadis_size` の独自検査は削除、二重の境界を持たない) untrusted な入力は `try_skadis_panel_sdf` を使うこと
- **破壊的変更:** `shelf_divider`: `hex_hole_pitch` が 0 / 負 / `NaN` / `±∞` / `limits::MIN_PITCH_MM` 未満の時、hex cutout の個数をこの値で除算する前に検査してパニックする (0.3.0 はこの個数が `RepeatFinite` の `count` に入り `as u32` キャストを経るため、退化した pitch を無意味な個数として silent に受理していた) untrusted な入力は `try_shelf_divider` を使うこと
- 監査 Law (`audit_law`) の証拠は有限で 0 より大きい数だけ、成立範囲は集合として比べ、`expect` の実測が有限でなければ `Undecided`
- `print_export::node_to_mesh` の破壊的修復は、修復の前後で `χ` が等しく孤立頂点が増えない時だけ採る
- TPMS 9 primitive (`gyroid` ほか) の `scale` は有限かつ 0 より大きく、`thickness` は有限でなければならない `.lol` text・`lol!` macro・`gyroid_infill` のどの入口でも検査する
- `emit` は数値を全有限値の shortest round-trip で書く (0.3.0 は絶対値 1e-6 未満を符号ごと `0.0` に丸めていた) `-0.0` や指数表記が出ることがある
- `Rotate` の `emit` は quaternion 形 `rotate_q(x, y, z, w, child)` で書く (bit 一致で読み戻せる) `rotate(x, y, z, child)` は入力として引き続き読む
- `stdlib` が組む `Rotate` は `alice_det_math` に基づく quaternion で、0.3.0 の `glam` 由来の値と最大 `3.80 * f32::EPSILON` 異なる 傾斜角と `rotate` の度数は `canon_angle_deg` で `(-180, 180]` に reduce してから使う (範囲内の値は bit 一致)

#### 識別子 (`law_id`)

- `law_id::LOL_SEMANTICS_ID` は 0.4.0 で入り、振る舞いから計算する pin の fold なので、読み方を変えるたびに動いた 先頭の pin は `alice-det-math` の識別子をそのまま再公開しているので、`alice-det-math` 0.5 への更新で過去の節目の値もすべて再計算した (以下は 0.5 での値): `4a3730c6…` → `65462378…` (監査の判定順序) → `4fb859fd…` (入力の読み方) → `2b4bef45…` (研究 Law の式の関数) → `403359f6…` (監査の量の導出) 0.4.0 の値は `403359f6…` 旧値は `tests/law_id_oracle.rs` に名前つきで残す
- 監査 Law の識別子 (`AuditLaw::law_id`) は `x-input` の型・`x-metric` の式・`x-at-least` を含む 同じ law file の識別子は上の値ごとに変わった (`gate_compares_nonzero` は `79d9f9b7…`、`identifier_feature_independent` は `23f9ce7d…`)

#### law file の文法 (公開仕様、`conformance/TASK.md`)

law file は他の言語の実装も読む公開の仕様なので、読み方の規則をここに挙げる 違反はすべて law file の誤り (読み飛ばさない、request は exit status 2)

- `x-` は宣言の予約接頭辞: trim 後に `x-` で始まる行は宣言として読み、小文字で 1 桁目から書いていなければ誤り NFKC で `x` / `-` になる文字 (全角ほか) にも及ぶ 知らない `x-` 行は誤り
- 宣言の行は keyword・ASCII の空白 1 つ・残り の形だけ 同じ名前の `x-input` / `x-metric` と同じ量への `x-at-least` が 2 度あれば誤り、`x-metric` が定めない量への `x-at-least` も誤り
- file は UTF-8、行は LF だけで分ける (LF の直前の CR は行末の一部) 制御文字は TAB・LF・CR LF の CR だけ、書式文字 (BOM ほか)・U+2028 / U+2029 はどこにあっても誤り
- 数は ASCII の 10 進 (`[+-]? (数字 [. 数字?] | . 数字) ([eE] [+-]? 数字)?`) で double として有限なもの `expect` の許容差と `x-at-least` の下限は負にできない (`-0` は 0)
- 宣言と項は決まった数の token だけ、`audit <名前>` の行は block に 1 つだけ、audit block は 1 つだけ
- `x-input` の型 (`number` / `integer` / `text` / `list of <型>` / `record(..)`、`optional`) と `x-metric` の導出の式 (`count` / `distinct` / `distinct(set(..))`)

#### 公開版の修正

- 0.3.0 の package は `lol.gbnf` を含まず (`src/bridge/mod.rs` の `include_str!` が package の外を指していた)、crates.io から取得した 0.3.0 は `llm-bridge` feature を有効にすると compile できなかった (既定の feature では compile できる) 0.4.0 は crate 内の `alice-lol/lol.gbnf` を読む (下の Fixed)

#### 依存と toolchain

- `alice-sdf` `1.9.0` → `6` (途中の 5.0 で `wide::f32x8` の field を持つ型に変わった、6.0 で `alice-det-math` 0.5 に揃う)
- `alice-physics` (`physics` feature) `0.14.0-preview.4` → `3.0`
- `alice-llm` (`llm-bridge` feature) `1.3.0` → `2`
- 新しい依存: `alice-zip` `0.10`、`alice-det-math` `0.5`
- `alice-lol-macro` `0.2.0` → `0.3.0` (公開版の 0.2.0 は `alice-sdf` 5.x と `glam` に直接依存しない crate で compile できない keyword があった)
- `rust-version = "1.90"` を宣言 (0.3.0 は宣言なし)

### Added

#### `SdfNode` 評価の意味論を pin する識別子 (`geometry_id`)

`law_id::LOL_SEMANTICS_ID` は監査 Law / 研究 Law の意味論専用で、`SdfNode` 自身の
数値評価 (上流の `alice-det-math` の算術世代、`canon_angle_deg` の度数正規化、
`rotate`/`rotate_q` の quaternion 構築、TPMS の `scale`/`thickness` 受理境界、`emit`
の `fmt_f32` canonical form) は対象外だった (`rotate_q` 着地で算術が 2 箇所変わった
が、どちらも識別子に現れなかった) `geometry_id::LOL_GEOMETRY_SEMANTICS_ID` がその
別の識別子 `law_id` と同じ設計 (pin は振る舞いから計算する digest、書き下した定数
ではない) を踏襲し、`LOL_SEMANTICS_ID` とは独立した値を持つ (片方の変更が他方を
動かさない) 初版なので遡及は無し (この識別子の導入前に landing 済の 3 件の意味論変更
— TPMS floor 緩和・`rotate_q` + Euler の det-math 切替・`fmt_f32` の完全 round-trip —
は前史として扱う) example: `geometry_id_demo`、oracle: `tests/geometry_id_oracle.rs`

pin は 8 本 (`alice-det-math` の識別子、度数正規化、Euler → quaternion、単軸 quaternion、
単位長の受理境界、TPMS の受理境界、`stdlib` の超越関数の経路、`fmt_f32`) で、
`LOL_GEOMETRY_SEMANTICS_ID` は `251e73bf84e00c4c1916184bdcbbb75e5cf3f74b62fd4adcbc3922dd18df907d`
Euler の pin は特別な角度 8 件・`[-pi, pi]^3` の 15^3 格子に加えて、符号付き 0 と打ち消しの格子
(`{±0, ±pi/6, ±pi/4, ±pi/2, ±pi}^3` の 1,000 件) を hash する 打ち消しで 0 になる成分の
符号は算術の形 (fma の引数側の符号反転 / fma の結果の符号反転 / fma を使わない形) で変わるので、
その違いで pin が動くことを unit test が 4 通りの別実装 (結果の符号反転、y の非 fma、x の非 fma、
platform の `sin_cos`) で確かめる `stdlib` の pin は超越関数を使う 5 構成 (`skadis_hook_s` /
`skadis_hook_j` / `countersink` / `dovetail` / `phone_dock`) を 17^3 点で評価した距離の bit
識別子は振る舞いだけを名乗り、計算の経路は名乗らない (platform の libm と `alice-det-math` が
probe の入力で一致すれば、経路を戻しても pin は動かない) 経路は `clippy.toml` の
`disallowed-methods` と、新しい CI job `geometry-digest` (Linux x86_64 / Windows / macOS aarch64
× debug / release で同じ記録値と比べる、どの試験も 1 件以上実行されることを確かめる) が担う

#### 公開版と同じ依存で macro の全 keyword を compile する gate (`scripts/registry_consumer.sh` / `scripts/macro_kinds.py` / `scripts/published_source_check.py`)

他の job は sibling crate を path (各 repo の main) で引くので、公開した `alice-lol` が crates.io から解決する版では一度も build されていなかった
上の macro の 2 件はどちらもこの差で見えていなかった

- `scripts/macro_kinds.py`: macro の parser の keyword (124 個) と各 keyword の引数の形を読み、keyword ごとに `lol!` を 1 回呼ぶ試験 `alice-lol/tests/macro_every_kind.rs` を生成する `--check` は試験 file が生成結果と同じでなければ fail、読めた keyword が 0 個なら fail (ci.yml の `wiring-guard` job と preflight)
- `scripts/registry_consumer.sh`: `alice-lol-macro` と `alice-lol` を package し、package した `alice-lol` だけに依存する crate を作って上の試験を compile・実行する package の manifest は path を持たないので、`alice-sdf` / `alice-zip` / `alice-det-math` は crates.io から解決される macro は package したもの (`[patch]`) を使い、patch が使われなかった・試験が走らなかった・`alice-*` が 2 版 link された場合も fail (ci.yml の `registry-consumer` job と preflight の full)
- `scripts/published_source_check.py`: workspace 内の依存 (path と version を両方持つもの) の版要求が crates.io で解決する版を取得し、手元の `src/` と比べる 違えば fail (版を上げて要求も上げる) 要求に合う公開版が無いものは pending (先に公開する) 依存が 0 件なら fail 0.2.0 の時点の手元で実行すると `src/codegen.rs` の差で fail する `scripts/test_published_source_check.py` (8 本) が歯を確かめる
- 破壊試験: 公開版の macro 0.2.0 に差し替えると `reach` の不足 1 件と `glam` 4 件で fail、`taper` を struct literal に戻すと `reach` で fail、1 keyword を `::glam` に戻すと fail、試験 file から keyword を 1 つ消す・parser の keyword を変えると `--check` が fail

#### branch の push で走る workflow に concurrency (`scripts/workflow_concurrency.py`)

- `ci.yml` に concurrency を置いた 同じ branch の新しい push が古い run を打ち切る (置き換わった run は runner を占有するだけ) main では commit ごとに別の group なので、main の commit の run は打ち切られない (group は待ちの run を 1 つしか持たず、古い待ちの run は cancel-in-progress によらず打ち切られるため) 実測: concurrency が無く、1 branch への 3 回の push が 3 本とも待ち行列に並び、main の CI が 1 時間以上待った
- `fuzz.yml` / `security-audit.yml` / `quality-deep.yml` も同じ規則にした (これまでは main でも打ち切っていたので、main の commit が cancelled = 未検証で終わりえた quality-deep は main の commit ごとに 4 shard・約 19 分走るが、law の判定器を変える push だけで発火する)
- `scripts/workflow_concurrency.py`: branch の push で走る workflow が top-level の concurrency を持ち、branch では置き換わった run を打ち切り、main では打ち切らない (main は commit ごとの group) ことを検査する (tag だけの push と push の無い workflow は除く、workflow が 0 件なら fail) 試験 `scripts/test_workflow_concurrency.py` CI の docs job と `scripts/preflight.sh` で走らせる
- `fuzz.yml` は `ci/**` の branch の push でも走る (同じ paths filter) これまでは main だけで、branch で green だった変更が main の fuzz で初めて crash を出すことがあった 共有の runner を使うので、同時に走る target は branch で 2、main で 4 (`strategy.max-parallel`)、権限は `contents: read`

#### 全 workflow の job に実行時間の上限 (`scripts/workflow_timeouts.py`)

- 全 workflow の全 job に `timeout-minutes` を置いた (直近の success の最長の約 3 倍、cache が無い時の build の余裕を含む: test 45 分 / clippy・msrv・gpu-parity 30 分 / fmt・docs・wiring-guard 15 分 / actionlint 10 分 / fuzz 20 分 / coverage 45 分 ほか) 上限が無いと、後片付けの step (`actions/checkout` の post) で止まった job が 6 時間 runner を占有する
- `scripts/workflow_timeouts.py`: `.github/workflows/` の全 job が job 単位の `timeout-minutes` を持つことを検査する (再利用 workflow を呼ぶ job は除く、step 単位の上限は数えない、job が 0 件なら fail) 試験 `scripts/test_workflow_timeouts.py` CI の docs job と `scripts/preflight.sh` で走らせる
- `docs/CI_TIMEOUTS.md`: 各上限の根拠 (直近の success の件数と最長、上限) 上限が後片付けの step の停止を終わらせるかは未観測 (止まった job は通常の cancel では止まらず force-cancel が要った)

#### 試験が repo の履歴を読まないことの検査 (`scripts/history_free_tests.py`)

- `scripts/test_*.py`、`conformance/*.py`、`tests/` 下の `*.rs` を走査し、`git show` / `git log` / `git rev-list` などの履歴を読む呼び出しと `<rev>~1:<path>` の形の参照を見つけたら fail、走査 0 件でも fail CI の clone は浅く (commit 1 つ)、履歴を読む試験は手元で通り CI で落ちる 試験 `scripts/test_history_free_tests.py` CI の docs job と `scripts/preflight.sh` で走らせる
- `scripts/test_law_ambiguity_lint.py` の分割前の Kepler の law は `git show` で読んでいたので、その内容を `scripts/testdata/kepler_energy_bounded_pre_split.law` に置いて file から読むようにした

#### law file の曖昧さ検査 (`scripts/law_ambiguity_lint.py`)

- `x-invariant` を持つ law は、判定が特定の積分法に限定されることを `claim` に明記しなければならない
- 同じ law が `input ... range` も持つ場合、有効範囲をどう測定したかを comment に明記しなければならない (script path を含む)
- 全 law の文面 (`claim` / `verdict` / comment) に実装言語固有の語 (`f64` / `Vec` / `::` パス / `.method()` 表記 / 数値 literal 表記 等) を書いてはならない、数値の型は言語中立に書く (`source` 行は引用として対象外)
- 比較した law file が 0 件なら fail CI と preflight は検査器自身の試験と `laws/spike` 全体の検査を走らせる

#### law file の適合性 corpus (`laws/spike/`, `conformance/`)

- `laws/spike/*.law`: 言語に依らない法則の記述 9 件 (`alice-lol/tests/spike_law_files_parse.rs` が既存の parser で読む)
- Kepler の law は積分法ごとに 2 件 (`kdk` / `dkd`) に分け、有効範囲を掃引で決めた (kdk e <= 0.77、dkd e <= 0.765) 根拠と再現手順は `conformance/kepler_range.md`
- `scripts/law_corners.py`: law file の range / x-integer / x-range / x-piece の行から有効範囲の corner を列挙する `scripts/law_corpus_cover.py`: corpus が corner を全て含まないと exit 1 (CI と preflight は両者の試験と corner 列挙を走らせる)
- `conformance/`: law file から corpus を生成する script、採点 runner、参照実装と欠陥のある変種、生成 → 採点 → 削除を 1 回で行う `score.sh`、must-red の対照 `controls.sh` corpus の生成には mpmath が要る (`conformance/requirements.txt`)
- `conformance/TASK.md`: 実装する側に渡す契約と law file の読み方 (言語に依らない) 監査の証拠は有限で 0 より大きい数、成立範囲は集合として比べる、数でない値は測られていないものとする、`x-list` に配列でない値は拒否、未知の law と欠けた入力は exit status 2 で標準出力に何も書かない、を明記 `PROTOCOL.md` はこれを参照する
- corpus と参照実装を `TASK.md` の規則に揃えた: 証拠は有限で 0 より大きい数 (負の数・text・`true`・`null` の件数は証拠にならない)、成立範囲は集合 (重複を含む同じ集合は `supports`)、配列でない成立範囲と `null` は `out_of_range`、`x-list` に数や object を渡すと拒否 それぞれの vector を corpus に足し、旧い証拠の読み方 (`REF_BUG=9`) と重複を残す範囲の比較 (`REF_BUG=10`) を `controls.sh` の must-red に加えた 参照実装は未知の law と欠けた入力で exit status 2 を返す
- 有限でない数と形の崩れた build の読み方を `TASK.md` と law file に明記した JSON に NaN と無限大の literal は無いが、double に収まらない literal (`1e400`) は無限大に読まれる 有限でない数は数でないものとし、量の法則の入力なら拒否、監査の量なら測られていない (`expect` は `undecided`) `identifier_feature_independent` は `builds` の要素数を形によらず数え (`builds` が配列でなければ測られていない)、要素が object でないか `features` が text の配列でない時は `feature_sets` を測られていないとし (`no_evidence`、subject `feature_sets`)、`id` が text でない build は識別子を持たないとする それぞれの vector を corpus に足し (326 件)、runner は無限大を `1e400` として送る `REF_BUG=11` (有限でない数を数と読む) と `REF_BUG=12` (形の崩れた build を空の feature set と読む) を must-red に加えた
- 監査の law への request に `inputs` key が無い時は `"inputs": {}` と同じ (何も測られていない) と `TASK.md` に明記した 参照実装はこれまで exit status 2 を返していた vector を足し (327 件)、旧い読み方 (`REF_BUG=13`) を must-red に加えた 量の法則では入力が欠けるので従来どおり exit status 2
- `"inputs": null` も `inputs` key が無いのと同じ (`{}`) とし、`inputs` が object でない (配列・text・数・真偽値) request と JSON object でない request は request の誤り (exit status 2、標準出力は空) と `TASK.md` に明記した 参照実装はこれまで traceback を出して exit status 1 で終わっていた 全 law に request の契約の vector を足し (361 件、request の誤りを期待する vector は runner が exit status 2 と空の標準出力を確かめる)、旧い読み方 (`REF_BUG=14`) を must-red に加えた
- `x-input` の行に型を書くようにした (`number` / `integer` / `text` / `list of <型>` / `record(<名前>: <型>, …)`、欠けてよい field は `optional`) 型に合わない値は**入力全体**が合わないとし (list の要素 1 つ・record の field 1 つで足りる)、監査では測られていない、量の法則では拒否とする (`TASK.md` に汎用の規則として明記) `gate_compares_nonzero` は `list of text`、`identifier_feature_independent` は `list of record(features: list of text, id: optional text)` 型の構文と照合は `scripts/law_schema.py` (試験 `scripts/test_law_schema.py`、`x-input` の行が 0 件なら fail)
- **判定の変更:** `identifier_feature_independent` で形の崩れた build (features の欠落・text でない features・object でない build・text でない feature・数や `null` の id) の判定は、これまでの `no_evidence` (subject `feature_sets`、数の id は `undecided`) から `no_evidence` (subject `builds`) に変わる corpus の 5 件が変わり、`null` の id の 1 件を足した (362 件) 理由: 型を持つ前は field ごとに読む規則を law ごとの文で書いていたが、型が記述する単位は入力全体なので、どの law にも同じ 1 つの規則が掛かる 旧い field ごとの読み方を `REF_BUG=15` として must-red に加えた
- `conformance/probes.json` と `conformance/check_probes.py`: 実装の間で答えが割れた入力 28 件と、`TASK.md` から手で書いた答え 実装を 1 つ渡すと全件を比べ、1 件でも違えば exit status 1、比べた件数が 0 なら 2 CI の docs job と `scripts/preflight.sh` が参照実装に対して走らせる (旧い読み方の `REF_BUG` 9 / 10 / 11 / 13 / 14 / 15 はいずれかの probe で違いが出る)

#### Law の識別子 (`law_id`) — 同じ主張に同じ名前

- `law_id::LawIdHasher` / `AuditLaw::law_id`: 監査 Law に内容由来の 32 byte 識別子を付ける (`alice-zip` の `LAW_ID_DOMAIN` を共有し種類の tag を足す形)
- 識別子は domain / 種類 / 算術の世代 / 主張から決まる **Behavior change:** 同じ text でも評価する算術が違えば別の識別子になる
- 値ごとに型と長さを書くので `["ab","c"]` と `["a","bc"]`、`u32 5` と `u64 5`、空の項と項の不在がそれぞれ別の識別子になる
- `law_id::LOL_SEMANTICS_ID` は `LOL_SEMANTICS_PINS` の fold で、pin は振る舞いから計算する (`audit_verdict_order_fingerprint`) 判定順序を変えると pin が合わなくなる
- 幾何の制約と研究の法則の識別子は未実装 (前者は正規形が失敗しうるため戻り値の形が変わり、後者は式に canonical な text 形が無い)
- `law_id.rs` を変異試験の対象に追加 (44 mutant / 30 caught / 見逃し 0、等価な 1 件は理由つきで除外)

#### 判定経路に platform 依存の超越関数が入るのを止める gate (`scripts/det_math_guard.py`)

Law は「同じ実測なら同じ判定」でなければならないが、`sin` / `cos` / `exp` 等は IEEE 754 が
値を規定しておらず platform の libm ごとに最後の 1 bit が違いうる 判定を出す file
(`law.rs` / `audit_law.rs` / `research_law.rs`) に限って直呼びを検査する
正しい丸めが要求される演算 (`sqrt` / `mul_add` / `powi`) は platform に依らないので落とさない
既存分は `scripts/det-math-baseline.txt` に理由付きで置くラチェットで、解消した行が残っていても
検査は red になる 対象 file が読めない / 呼び出しを 1 件も見ていない場合も red

#### 監査の量の導出を式にし、LOL が読む (`law_input::MetricExpr` / `law_input::measurements`)

- `x-metric <名前> = <導出>` の導出は `count(<入力>)` / `distinct(<入力>[].<field>)` / `distinct(set(<入力>[].<field>))` の式 (`conformance/TASK.md` に文法) 値は型も含めて比べ (text の `"1"` と `"1.0"`、text と数は別)、`set` は field の list を順序と重複を無視した集合として読む `optional` な field が 1 つの要素で欠ければ測られていない、入力が測られていなければ導く量もすべて測られていない、空の list では 0 `x-at-least` は下限未満と測られていない量を 0 とする `x-metric` が定める名前は request から読まない
- `law_input::measurements(law, inputs)`: law file の宣言 (型を持つ入力 / range 項 / `x-metric` / `x-at-least`) から監査の実測を作る 特定の law を知る code は残っていない (`examples/audit_conformance.rs` は `laws/spike/` の `kind audit` の law file すべてを受け、参照実装も law file を読んで同じ規則で導く)
- `identifier_feature_independent` の `x-metric` 3 行を式にした corpus に型と text の比べ方・空の集合・集合の重複・request の同名の量の vector を足した (369 件、Rust と参照実装の答えの違いは 0 件)
- **識別子の変更:** `AuditLaw::law_id` は `x-metric` の式 (正規形) と `x-at-least` を含む `LOL_SEMANTICS_PINS` に「監査の量の導出」(`law_input::derivation_fingerprint`、固定の law と request 13 件を読んだ量の hash) を足し、`law_id::LOL_SEMANTICS_ID` を `764a7373…` から `0734b285…` に再記録した 監査の Law の識別子: `gate_compares_nonzero` `9db6657a…` → `79d9f9b7…`、`identifier_feature_independent` `59148865…` → `23f9ce7d…` 旧値は `tests/law_id_oracle.rs` に残す `x-input` / `x-metric` / `x-at-least` は宣言なので、識別子と指紋は名前の順に並べて hash する (行の順序では動かない、項の順序では動く) 同じ名前の `x-input` / `x-metric` と同じ量への `x-at-least` が 2 度ある law file は読めない (`LawFileError::Duplicate`、同じ text の繰り返しも) Rust・参照実装・corpus 生成器で同じ扱いにし、その law への request は exit status 2 宣言の行は keyword・ASCII の空白 1 つ・残り の形だけを読む (tab・空白 2 つ・no-break space、綴りの違う keyword、知らない `x-` 行、`x-metric` が定めない量への `x-at-least` は law file の誤り `LawFileError::Declaration`、読み飛ばさない) law file は UTF-8 で、行は LF だけで分ける (LF の直前の CR は行末の一部) 制御文字は TAB・LF・CR LF の CR だけを許し、それ以外の制御文字 (LF の続かない CR、file 末尾の CR を含む)、書式文字 (BOM・zero-width space ほか、表を `conformance/TASK.md` に書いた)、U+2028 / U+2029 がどこかにあれば (注記の中でも) 読めない これまで BOM の後の `x-input` は両方の読み手で黙って読み飛ばされ、CR・VT・FF・NEL・U+2028 などを行末に使うと Rust と参照実装で答えが割れていた 表は両方の実装に書き、Python の unicodedata の版に依らない `x-` の予約は NFKC で `x` / `-` になる文字 (全角の `ｘ` `－` ほか) にも及ぶ `scripts/line_split_guard.py` は読み手が `splitlines()` / `lines()` を使っていないことを検査する law file の数 (`x-at-least` の下限、`expect` の値と許容差) は ASCII の 10 進 (`[+-]? (数字 [. 数字?] | . 数字) ([eE] [+-]? 数字)?`) で double として有限なもの (`runtime_parser::law_number`) `nan`・`inf`・`1_0`・`0x2`・全角や ASCII でない数字・`1e400` は読めない (これまで Rust は `parse::<f64>`、参照実装は `float()` で読み、受理の範囲が割れていた) `expect` の許容差と `x-at-least` の下限は負にできない (`-0` は 0) `audit <名前>` の行は block に 1 つだけ 宣言と項は決まった数の token だけを読み (余分・不足、audit block の知らない行、`audit` の名前の欠け、項の無い block、閉じない block、2 つ目の `begin audit` は読めない)、参照実装も Rust の `parse_law` と同じ規則で読む `conformance/law_line_fuzz.py`: 正しい監査の law file の宣言の行を 1 か所ずつ崩し (空白の種類・数・位置、no-break space・zero-width space・BOM・全角、大文字小文字、改行の種類、NUL、長い行) と各区切り文字を行末に使う case ・数の綴りと token の数を崩す case と固定の seed の 2 か所の組で 562 件を Rust と参照実装に読ませ、受理 (同じ判定) か拒否かが一致することを確かめる (違いが 1 件でも、比べた件数が 400 未満でも fail、seed を出力する) CI (macOS の既定 feature) と `scripts/preflight.sh` で走らせる `x-` は宣言のための予約接頭辞: trim 後に `x-` で始まる行は (大文字でも、前に空白や tab があっても) 宣言として読み、小文字で 1 桁目から書いていなければ law file の誤り (散文で行頭に `x-` が来る時は書き方を変える) law file を持つ probe 22 件 (`law_text`、`LOL_LAW_DIR` で読ませる) で答えの違いは 0 件 正しい law の識別子は変わらない

#### 研究 Law の式に `atan2` / `min` / `max` (`research_law`)

- `LawExpr` が `atan2(y, x)` (点 `(x, y)` の角度、値域 (−π, π]、負の x 軸は +π)、`min(a, b, …)` と `max(a, b, …)` (2 個以上、等しい引数は先の方を返すので 0 の符号も決まる) を読む 評価は `alice-det-math` (`atan2_64`)、0 の引数の符号は読まない (`-0` は `0`、負の x 軸は常に +π、原点は +0、表を `conformance/TASK.md` に書いた)、次元は `atan2` の 2 引数が同じで結果は無次元、`min` / `max` は全引数が同じでその次元 引数の数が合わない呼び出しは `ResearchLawError::ArgumentCount` 試験 `tests/analytic_research_functions.rs` (π の分数と定義から書いた期待値、`min` / `max` は 3〜5 引数で極値を先頭・途中・末尾に置き、等しい引数は 0 の符号で先の方を確かめる)
- `laws/spike/four_bar_rocker_angle.law` の `x-expr` 3 行を `output` / `let` にし、`oracle` 4 行を足した (2 円の交点を 50 桁で別の式から計算した値、入力は law file の text を double として読んだ値) LOL 自身が four_bar の law を評価・次元検査できるようになった `conformance/TASK.md` の式の関数に 3 つを足し、`x-expr` の行を外した (使う law が無い)
- **識別子の変更:** `LOL_SEMANTICS_PINS` に「研究 Law の式の関数と引数の数」(`research_law::expression_functions_fingerprint`、固定の式 42 件の読めたか・値の bit の hash) を足し、`law_id::LOL_SEMANTICS_ID` を `e1b05c47…` から `764a7373…` に再記録した 監査の Law の識別子も動く 旧値は `tests/law_id_oracle.rs` に残し、新旧が違うことと旧値が fold であることを試験する
- `research_law` の module doc の「`exp` などは platform の数学 library」は誤りで、`alice-det-math` を使う (この変更の前から) 文を直した

#### 入力の読み方を LOL が持つ (`law_input`)

- `law_input::parse_json`: request の JSON を読む (RFC 8259、数は `f64` で読み double に収まらない literal は ±∞ (400 桁の整数も)、`NaN` / `Infinity` は誤り、同じ key は後の方、入れ子は request の object を 1 段目として 512 段まで、孤立した surrogate の escape は誤り) この読み方を `conformance/TASK.md` に書き、参照実装 (`conformance/ref_impl.py`) を揃えた JSON の端の request 32 件を `conformance/probes.json` に足した (Rust と Python の答えの違いは 0 件、旧い読み方の参照実装では 13 件が違う) request は UTF-8 で、UTF-8 として読めない byte は request の誤り (exit status 2) 参照実装は標準入力を byte で読み、誤りの経路の中で UTF-8 として解く `conformance/check_probes.py` は byte で request を送り (`raw_hex`)、実装が標準エラーに traceback か panic を出したら終了 status によらず不一致とする (比べた件数が 0 なら exit 2)
- `law_input::InputType`: `x-input` の型 (`number` / `integer` / `text` / `list of <型>` / `record(<名前>: <型>, …)`、欠けてよい field は `optional`) の構文・正規形 (`canonical`)・照合 (`matches`) 型に合わない部分が 1 つでもあれば入力全体が合わない `null` は欠けていない
- `law_input::read`: `x-input` を 1 つ読む 型に合わない値は監査では測られていない、量の法則では拒否
- `law_input::audit_law_from_file`: law file を監査の Law として読む (audit block の項と `x-input` の型) `AuditLaw::with_input` / `AuditLaw::inputs` を足した
- `examples/audit_conformance.rs`: `conformance/TASK.md` の契約を監査の law 2 本について本 crate で実装した CLI CI (macOS の既定 feature) と `scripts/preflight.sh` が `conformance/probes.json` の該当 probe に通す (Python の参照実装と同じ答え、corpus の監査 57 件も一致)
- **識別子の変更:** `AuditLaw::law_id` は `x-input` の型 (正規形の text) を含む (型を持つ入力が無い Law では、同じ `LOL_SEMANTICS_ID` のもとで入力の型を入れる前と同じ値になる) `LOL_SEMANTICS_PINS` に「入力の読み方」(`law_input::input_reading_fingerprint`、固定の request text 32 件を JSON の読み・型の照合・監査と量の法則の扱いの経路で読んだ結果の hash) を足し、`law_id::LOL_SEMANTICS_ID` を `bc2befdc…` から `e1b05c47…` に再記録した **挙動変更:** 識別子は `LOL_SEMANTICS_ID` を含むので、監査の Law の識別子はすべて動く `laws/spike/` の監査の Law 2 本: `gate_compares_nonzero` `618141ea…` → `88a5b038…`、`identifier_feature_independent` `659c668b…` → `b599ff77…` (残り 7 本は量の法則で、識別子をまだ持たない) 理由: 入力の読み方が識別子の外にあると、同じ識別子と同じ request で判定が変わる (型に合わない build の判定を入力全体で読むように変えた変更がそれに当たる) 旧値は `tests/law_id_oracle.rs` に残し、新旧が違うことと旧値が pin の fold であることを試験する

#### 監査 Law — 検査を「何が成立すべきか」として書く (`audit_law` + `parse_law`)

`law` (幾何の制約) と `research_law` (データに対する式) に続く 3 つ目の Law 一致を検査する対象が
**測定そのもの**で、検査器が何件比べたか / 既知の違反がどこまでかを主張する 判定は 6 値
(`Supports` / `NoEvidence` / `Breaks` / `OutOfRange` / `ParameterUpdate` / `Undecided`)

```text
audit lock-single-version
evidence packages
expect unbaselined_duplicates == 0
range alice-det-math 0.3.2 0.4.0
```

**Law は測り方を書かない** 数値を渡すのは検査を走らせる側 (`Measurements`) なので、同じ Law を
Rust からでも別の言語からでも食わせられる 真偽の 2 値では「測れていない」と「違反した」が同じ失敗に
なり「判定不能」を表現できないため、`research_law::ResearchVerdict` と同じ考え方で証拠に対する判定を分けた
証拠は期待値より先に判定するので、空の実測で `0 == 0` が偶然通ることはない

`LAW_SYNTAX` を構文表に追加し、`parse_law` の dispatch と README の `syntax-law` 表との 3 者一致を
既存の仕組みで強制する (語彙を足して parser か README を足さなければ red) 文法 (`lol.gbnf`) にも
`law` を root の選択肢として追加したので、制約デコードで Law を書ける Law の metric 名と成立範囲の
key は測る側が決めるので列挙できず、ここだけ開いた識別子 (`ident`) を使う

`tests/audit_law_parity.rs` が `scripts/lock_single_version.py` の試験入力 13 件で判定の一致を確かめる
(残る 3 件は lock の読み方なので測る側の責務) `scripts/law_tests.sh` に登録済
`examples/audit_law_demo.rs` が公開入口 (Law の構文解析 → 実測 → 6 判定) を通して実行する

#### 文法 file の 2 つの写しが同一であることの検査 (`tests/gbnf_copy_is_in_sync.rs`)

`alice-lol/lol.gbnf` (正典) と `skills/lol-sdf/references/lol.gbnf` (配布に同梱する写し) を byte で比べる
片方だけ編集しても気付けない状態だった — `lol_gbnf_test` は正典しか読まず、しかも `llm-bridge`
feature 配下なので feature 無しの run では 0 test で通る 本 test は feature を要求しない

#### 同じ `alice-*` crate が 2 版以上 lock に入っていないことを検査する gate (`scripts/lock_single_version.py`)

semver 非互換な要求 (`^0.3` と `^0.4` 等) が混ざると cargo はどちらも正当な解決として 1 つの build に両方を link する
法則を評価する crate と法則を保存する crate が別の版の算術 crate を引くと、同じ法則が 2 通りに評価されうるが、
片方だけを相手にした bit 一致試験は green のまま通るので差が出口に現れない
`Cargo.lock` の `alice-` で始まる package が 2 版以上あれば fail し、既知の分は `scripts/lock-duplicates-baseline.txt` に
`<crate 名> <版> <版>` で載せる 解消した行が残っていても fail する (ラチェット) 読めた package が 0 件なら fail する
third-party の重複 (`syn` / `thiserror` 等) は上流の都合で日常的に起きるので対象にしない
`scripts/test_lock_single_version.py` (16 本) が各検査の歯を確かめる ci.yml の `wiring-guard` job (3 OS) と preflight で実行
現在の baseline は `alice-det-math` の 1 行で、`alice-lol` 自身と `alice-zip` / `alice-physics` が `^0.4` を、`alice-sdf` が `^0.3.1` を要求するため
(`alice-sdf` の要求を `5.1` に上げて解消、baseline は 0 行 下の Changed を参照)

#### README とコードの一致を検査する gate (`scripts/readme_sync.py`)

README.md / README_JP.md の構文表 (グループごと) が `alice-lol/src/syntax_table.rs` の名前の一覧と過不足・重複なく一致すること、
`lol!` マクロが受け付ける名前が `stdlib` グループと `RUNTIME_ONLY` を除いた構文表と一致すること、
法則表が `law::Constraint` の variant と一致し各行の根拠が `Constraint::evidence_class` の返す値と一致すること、
`research_law` の判定表が `ResearchVerdict` の variant と一致すること、feature 表が `[features]` と、MSRV 行が `rust-version` と一致すること、
最初の ```` ```rust ```` block が crate doc の doctest と同一であること、相対リンクの実在、英日の節数を検査する どの検査も比較 0 件なら fail
`scripts/test_readme_sync.py` (27 本) が各検査の歯を確かめる ci.yml の `docs` job (3 OS) と preflight で実行

#### parser の名前の一覧と、それを parser と突き合わせる test (`alice-lol/src/syntax_table.rs`)

runtime parser は名前の `match` で dispatch するので、名前の一覧を test 専用 (`#[cfg(test)]`) の表として置いた
test が 2 方向で一致を確かめる: `parse_expr_inner` / `parse_intent` の dispatch の腕を source から読んだ集合と表が一致すること、
表の全名前について不完全な呼び出しが「unknown」以外の error になること (未知の名前の対照つき) 公開 API は変えていない

#### 法則の oracle を target ごとに走らせる step (`scripts/law_tests.sh`)

`law_tests` / `law_corpus_oracle` / `analytic_law` / `test_field_law_oracle` / `analytic_research_law` / `research_law_bit_exact` /
`interior_lipschitz_bound_probe` / `print_tests` / `analytic_robot_law` / `alice-lol` の `law` unit test と、
feature `physics` の `analytic_thermal` を 1 target ずつ `scripts/cargo_test_nonzero.sh` に通し、0 件実行なら fail にする
`law::` / `research_law` を使う test file が一覧に無い場合も fail
preflight では target ごとに実行する CI では同じ target を走らせ直さず、test job の `cargo test` の log を
`scripts/law_tests_from_log.py` で読み、各 target が log にあり 1 件以上実行されたかを確かめる (既定 entry と `physics` entry)

#### 公開文書と tracked file の語彙検査 (`scripts/docs_lint.py`)

README.md / README_JP.md / CHANGELOG.md と全 tracked file について、開発の進め方を表す語・内部の記録名・機器名・
private address を検査し、CHANGELOG の版見出しの順序と `[Unreleased]` の分類 (各 1 回、絵文字なし) を検査する
固有名は SHA-256 で照合し、検査器に平文で持たない 言語モデル向けツールの package を置く directory では、
その package 形式の名前をその中でだけ許す (その directory への path は語として数えない) ci.yml の `docs` job (3 OS) と preflight で実行

#### `alice-lol`: `research_law` (単位付きの多変数の研究 Law)

`research_law::ResearchLaw` を追加 式を文字列で書き (`+ - * / ^`、単項マイナス、括弧、`exp` / `ln` / `sqrt` / `sin` / `cos`)、
入力と parameter に単位 (`Pa` / `kPa` / `J/(mol*K)` / `m^3` / `L` / `m/s^2` 等、SI への倍率と 7 基本次元) を持たせ、構築時に次元を検査する
(`+` / `-` は同次元、`exp` 等の引数は無次元、指数は定数で結果の次元が整数、式の次元が出力と一致)
`evaluate` は宣言した単位で入力を受け SI で評価して出力の単位で返し、成立範囲の外・非有限の入力は `OutOfRange`、0 除算等の非有限な途中値は `NonFinite` を返す (外挿しない、NaN を `Ok` で返さない)
`compare` は `Bridge` (入力名の対応) で単位を換算して 2 つの式を同条件で評価し、差と相対差を返す (次元の違う対応は error)
`ingest` は新しい観測を `alice_zip::law::SignalLaw::ingest` と同じ規則順で 支持 / parameter 更新 / residual 増 / 破綻 / 範囲外 / 証拠なし に判定する
parameter 更新は全 parameter の最小二乗 (中心差分 Jacobian、部分 pivot 付き消去、step 半減、反復上限と収束閾値は公開定数) 残差統計は保持した観測から測る
`ValidRange` / `ResidualStats` / `Provenance` / `IngestPolicy` は `alice-zip` (0.5、no_std の `law` module) と共有し、`alice-zip` を依存に追加 (default feature なし)
example `research_law_demo` と解析解 oracle `tests/analytic_research_law.rs` (理想気体 / 自由落下 / kPa・L と SI の比較 / 判定 / 退化入力) を追加
SDF の幾何制約を扱う既存の `law` module は変更していない

#### `alice-world-auditor`: Phase 5 3 値判定 (`audit`、2026-10-04)

`audit(body, config, goal, params) -> Audit` を追加 整数格子の探索で得た行動列を、渡された `PhysicsConfig` から作った新しい world で再生し、
位置の AABB 包含 (3 軸) と線速度の `Fix128` 厳密 0 が成立し、かつ engine の overflow flag が立っていない時だけ `Proven` (証跡 = 行動列) を返す
それ以外は理由付きの `Undecided` (`BudgetExhausted` / `ReplayMismatch` / `Overflow` / `InvalidInput` / `OutOfSearchRange` / `NoActuator`)
`Violated` は空の target と、入力なし (`a_max_axis == 0`)・静止・重力 0・target 外の 2 件のみ (1-D で `a_max_axis > 0` なら必ず届くため、
法則から到達不能を一般に示すことは非目標) `Audit::verdict()` で `Verdict` に落とせる 探索の深さ上限 `MAX_AUDIT_FRAMES` (4096) を公開

`Proven` になる十分条件は `a_max_axis * dt` と `dt` が dyadic (`Fix128` で厳密)、damping 1、goal 軸方向の重力 0 `a = 5, dt = 1/60` の
537 frame の計画は engine 上で `x = 100.1000082` (target 上端 100.1 の外) / 速度 約 `-1.7e-15` で終わるので `Undecided` になる
README (英日) と crate doc に「k 粒度の macro-action 空間で、整数格子上で厳密に最適」の主張と粒度を明記

#### `alice-world-auditor`: Phase 4 探索実装 (IDA\* over 整数格子、2026-10-03)

`lower_bound_frames` / `plan` の `todo!()` 本体を実装 1-D bang-bang 制御を厳密整数格子 (`S` = 速度 index, `D` = 位置 index) に変換し、frame 粒度
(`k = 1`) の IDA\* で探索する `AtRest` の判定は lattice 内部の整数 `S == 0` で行い、実 `alice-physics` world の XPBD 再導出速度を `== Fix128::ZERO`
で比較しない (engine は位置差分 × 逆数で毎 substep 速度を再導出するため、`Fix128` でも厳密 0 にならないことを実測で確認済み)

Phase 3 oracle 3 本 (`tests/phase3_search_oracles.rs`) の `#[ignore]` を全て解除、green 確認済み 実装前に発覚した oracle 側の矛盾 3 件
(`lower_bound_frames` の signature に `Goal` が無く (a)(b) が両立不能 / (b) の自己検算 assert が誤り (49→110) / (c) の期待値が既定 `PhysicsConfig`
の damping で到達不能) も同時に解消

#### 配線ガード (`scripts/wiring_guard.py`) を導入 (2026-10-02)

実装したが production から呼ばれていない `pub` / `pub(crate)` item と、理由の無い
`#[allow(dead_code)]` の新規追加を CI で止める検査器を ALICE-Physics から移植した
Cargo workspace の全 member (`alice-lol` / `-ui` / `-humanoid` / `-robot` / `-datagen` / `-macro`) が対象

- `scripts/test_wiring_guard.py`: 検査器自身の oracle 79 本
- `scripts/wiring-baseline.txt`: 既存の違反 (unwired 171 件 / dead_code 3 件) を記録するラチェット 既存分は解消しておらず、新規の違反だけが fail する
- CI: `wiring-guard` job (ubuntu / macOS / Windows) と `scripts/preflight.sh` の step を追加

#### 3 層に閉形式 oracle 90 本 (2026-10-01)

- `alice-lol/tests/analytic_print_export.rs` 21 本 — 発散定理による体積と球 /
  直方体 / トーラスの閉形式、解像度収束、水密性 (境界 edge / 非多様体 edge /
  Euler 標数)、STL binary layout (`84 + 50n`)、3MF の mm 宣言、`scale_mm` の
  3 乗則、DC 経路の同一 invariant。変異捕捉 0/10 → 9/10
- `alice-lol/tests/analytic_hardsurface.rs` 40 本 — ISO 4762 の `k = d` (7 サイズ)、
  ISO 10642 の `dk = 2·d` (M2.5 のみ規格範囲外として逸脱を明示 pin)、面一の
  代数恒等式、90° テーパーの円錐からの復元、すきま嵌めの径差、押出スタジアムの
  厳密距離、片持ち梁のスケーリング指数。変異捕捉 2/12 → 12/12
- `alice-lol-robot/tests/analytic_robot_law.rs` 29 本 — 閉 AABB membership の
  全件突合 (7³ 点 × 4 verb)、閾値ちょうど pass / 1 ulp 上 fail、角度の偶関数性、
  単調性、`LatentIntent` のピタゴラス数と斉次性、合成の連結則

#### 法則検証器に第 2 の証明経路 (Lipschitz 包囲) を入れた (2026-09-30)

距離依存の法則は区間演算だけで「箱に表面なし」を証明していたが、区間は健全でも
依存性問題で膨らむ。真の核 5 件 (`heart` / `cut_sphere` / `link` / `capped_torus` /
`death_star`) の未決定領域を総当たりで測ると、区間 `[-5.5, +6.53]` に対し真の範囲は
`[+1.58, +1.62]` で、セル幅の約 300 倍に広がっていた。解像度を上げても幅は縮まらない。

そこで距離場が `L`-Lipschitz であることを使い、箱の中心 `c` と半対角 `ρ` から
`[f(c) − L·ρ, f(c) + L·ρ]` を第 2 の包囲として作り、区間との共通部分で締めるように
した。上記 5 件では `|f(c)| = 1.60` / `L = 1.0` / `L·ρ = 0.027` なので 59 倍の余裕で
符号が確定する。

判定が区間に依存する 3 箇所 (`probe_pair` / `gap_exceeds` / `probe_ball`) すべてに
配線した。`probe_pair` だけに入れた時点では `Contact` の判定が 1 件も動かなかった
(下界は `gap_exceeds` の別ループが出しているため)。

`eval_lipschitz` の契約は外部 (`f ≥ 0`) 限定なので、箱の中心が実体の内部にある時は
包囲を主張しない。この gate を省いた実装は `tests/analytic_law.rs` の
`undecidable_node_is_reported_not_passed` が捕らえた。

2 つの包囲の共通部分が空になった箱は、どちらも信用できないので未決定として扱う
(証明も反証もしない)。

効果 (corpus 244 scene、決着率は resolution 4 / 8):

| constraint | 何を問うか | 変更後 | 変更前 |
|---|---|---|---|
| `NonOverlap` | 箱が外部にあるか | 95.5% / 95.9% | - / 91.4% |
| `Contact` | gap が範囲内か | 88.1% / 88.9% | 85.7% / 86.1% |
| `MinThickness` | 内部の肉厚 | 87.7% / 92.2% | 87.7% / 92.2% |
| `Reachable` | 連結性 | 17.4% / 25.4% | 17.4% / 25.4% |

probe 3 半径すべてで未決定に残る構造 (真の核) は `NonOverlap` が 9 件から 0 件、
`Contact` が 11 件から 1 件になった。`MinThickness` と `Reachable` は内部と連結性を
問うため、外部限定の契約では減らない。

#### 区間包囲の健全性を corpus 全件で検査する oracle (2026-09-30)

`tests/law_corpus_oracle.rs::interval_enclosure_contains_the_brute_force_truth` を
追加した。corpus 全 construct について、箱ごとの区間包囲が総当たりの点評価を含むか
を突き合わせる。`NonOverlap` の決着は区間の下界を見るので、下界が真の最小値より
高いと誤った合格になる。

`alice-sdf` 側で `rounded_cone` の 1 件が外れる (外れ量 0.35)。外接球半径に
`(2h).hypot(max(r1,r2))` を渡しているが、丸め錐のキャップは球なので真の外接半径は
`h + max(r1,r2)` で、`max(r1,r2) > 1.5·half_height` のとき外接球が実体より小さくなる。
判定器は包囲の矛盾を検出した箱を未決定にするため、この差が合格に化けることはない。

#### `laser_pattern` と `alice-lol-humanoid` の閉形式 oracle (2026-09-30)

どちらも数式が閉じているのに、検証が「出力が空でない」「要素が 1 個ある」と
いった構造の確認に留まっていた。`laser_pattern` に変異を 10 種入れたところ
**9 種が既存 30 test を全 green で通過**する (捕まるのは halftone の符号反転
1 件だけ) 状態だったので、教科書の式と直接突き合わせる oracle を置いた。

- `alice-lol/tests/analytic_laser_pattern.rs` (27 本) — ロドネア曲線の花弁数
  (k 奇数 → k / 偶数 → 2k)、Vogel 螺旋の黄金角と面積一様性、ハイポトロコイドの
  極半径・周期・尖点数、hatch の法線方向間隔が角度に依らず `spacing` である
  こと、`δ=π/2` の lissajous が厳密な円であること、halftone の階調特性、
  誤差拡散の階調保存 (格子を細かくすると誤差が収束する) と Bayer 閾値行列の配置
- `alice-lol-humanoid/tests/analytic_humanoid.rs` (13 本) — 骨格比率の定義式、
  相似性、左右鏡像、BVH の単軸四元数・チャネル合成順・度単位・位置チャネルの
  名前対応

変異の捕捉率は laser_pattern が 1/10 → 14/14、humanoid が 11/11。

`MorphologyParams::height` の doc は「全身高」だが、頭頂は `height/2`、足首は
`−height·leg_ratio` なので実際の全高は `height·(0.5+leg_ratio)` になる。
宣言頭身と見た目の頭身が一致するのは `leg_ratio = 0.5` の時だけで、`chibi`
preset は宣言 3.0 に対し実測 2.7。現状を固定する test を置いてある。

#### `LawReport::hard_verdict()` と `HardVerdict` (2026-09-30)

`Priority::Hard` 制約の判定を 3 値 (`Proven` / `Violated` / `Undecided`) で返す
accessor を追加した。`HardVerdict::is_proven()` は `Proven` だけを `true` にする。

追加した理由は、**「Hard 制約が証明付きで満たされた」を表す述語が無かった**こと。
既存の 2 つはどちらも gate に使えない:

| 述語 | Hard が判定不能の時 | 問題 |
|---|---|---|
| `!has_hard_violations()` | `true` | 判定できなかった標本が合格側へ倒れる |
| `all_passed()` | `false` | `Priority::Soft` の判定不能でも `false` になり、Hard 制約だけの主張には過剰 |

中間が無いため呼び出し側は前者を選び、解像度不足で決まらなかった標本が
合格として通っていた。`has_hard_violations()` は doc 契約どおり
「証明か反例のある違反」だけを見る関数なので意味は変えていない。

違反と判定不能が同時にある時は `Violated` を返す (反例のある側が証拠として
強いので、そちらを捨てない)。

#### 呼び出し側の棚卸し (2026-09-30、同日追加)

既存の `!has_hard_violations()` 9 箇所を読んで分類した。**締めるべきは 1 箇所だけ**で、
残り 8 箇所は「Modelled な法則が `Priority::Hard` を名乗っていない」ことや
「違反の部分集合を選ぶ」ための正当な用法だった (一括で置換すると、違反が出ることを
期待している assertion を壊す)。

- `tests/law_corpus_oracle.rs` の `gradient_bound_never_contradicts_the_static_claim`
  を `hard_verdict().is_proven()` に変更。**締めても green** で、この test の合格が
  「判定不能を合格に倒したもの」ではなく **証明された合格**であることが確定した
  (`GradientBound` の空振りは別軸 = 渡している静的上界が緩いこと)
- 同 file の `verdict()` helper を `hard_verdict()` の `match` に単一源化
  (本 file の law は全て `Law::hard` なので結果は不変)

#### `push` trigger 初回発火で出た生存変異 5 件の判定 (2026-09-30、run 36667642110)

trigger を足した初回発火で **生存変異 5 件**が出た。**いずれも同 commit で `--re` に足した
`hard_verdict` / `is_proven` のものではなく、既存関数**だった。2026-09-27 の前回 green 以降に
`law.rs` を触った commit は 9 本あり、うち `86b6fdb`「NonOverlap / Containment の残差を場の値から
実距離にする」が該当 2 関数そのもの。**trigger 不在 × main 直 push のため 3 日間不可視**だった。

`.cargo/mutants.toml` の規約 (等価 / 未達成 の区別 + 理由 + 実測日 + run id) に沿って判定した:

| 変異 | 判定 | 理由 |
|---|---|---|
| `delete - in check_non_overlap` / `check_containment` | **未達成** | `residual.min(-f32::EPSILON)` の clamp。差が出るのは `\|residual\| < f32::EPSILON` の時だけで、**単位スケールの f32 分解能は約 1.19e-7 = `f32::EPSILON` 自身**なので `0 < depth < EPSILON` は 2 値の差として表現できない。既存の `delete - in probe_pair` と同じ idiom・同じ理由 |
| `replace > with >= in gap_exceeds` (2 件) | **未達成** | `lo == 0.0` を厳密に作れない。`sdf_interval` は**外側丸め**なので `lo` は真値以下へ丸められ、厳密 0.0 が構造的に残らない (同型: `a02ab82` で alice-sdf 4.0 の外側丸めにより `interval_sign` の test が測れなくなった)。**方針は現状の `>` を維持** = `lo == 0.0` の箱を刈らず細分する保守側 |
| `replace match guard sign == outside with true in probe_ball` | **等価** | 一様に反対符号の箱は**表面を含まない**ので、この arm の bisect は「centre は外・箱の最近点は内 ⇒ 線分が必ず表面を横切る」という**近道**でしかない。guard を潰すと近道が消えるだけで、真の最近交点は混合符号の箱 (`None` arm) が返すため `best` の最小値は不変。差は探索順と枝刈り効率だけ |

除外の自己検査も実施: 追加した 4 regex が実 mutant 名に当たること (`--list` で 5 件が消える) と、
**`hard_verdict` / `is_proven` の 4 mutant が測定対象に残っていること** (除外しすぎていない) を確認した。

#### `quality-deep.yml` に `push` trigger を追加 (2026-09-30)

それまでは `pull_request` / `schedule` / `workflow_dispatch` だけで、**main 直 push を
既定運用とするこの repo では `pull_request` が事実上発火せず、実効 gate が週次 cron
だけ**になっていた。実測として、`hard_verdict` を足して `--re` にも登録した commit
(`7faf75b`) が mutants の測定を 1 度も通らずに main に載った。

`paths` は `pull_request` 側と同一内容 (判定器と判定器 test に限定) にしてある。
片方だけに足すと「PR では測るのに直 push では測らない」が残る。

`tests/law_tests.rs` に 6 本追加 (3 分岐 + Soft 判定不能の独立性 + 違反優先 +
既存 `has_hard_violations` の契約を記録する 1 本)。3 分岐それぞれに変異を入れて
red になることを実測済み。`quality-deep.yml` の `--re` に `hard_verdict` と
`is_proven` を追加した。

#### `Thermal` を実温度場にする `ThermalField` (`physics` feature、2026-09-29)

`Thermal` は「熱源近傍の 表面セル数 / 内部セル数 比」という**幾何 proxy**
だった。0.4.0 で場の値の距離への流用はやめたが、**放熱面積比そのものが
熱の物理ではない**ことは変わっていなかった。

`alice-physics` の 3D 熱伝導 solver
(`transient_thermal::transient_step_3d` + `ThermalMaterial`) で温度場を解き、
**「最高温度 ≤ 上限」**で判定する `Constraint::ThermalField` を追加した。

`physics` feature は `alice-physics` (AGPL-3.0-or-later) を依存に入れる。`deny.toml` に exception は足していない。

#### 境界条件を 1 つに決めず、両端で挟む

表面からどれだけ熱が逃げるか (対流熱伝達率 `h`) は形状と設置環境で決まり、
設計時には分からない。`h` を決め打ちすると、その値が外れた分だけ判定が嘘に
なる。最高温度は `h` に対して**単調に減少**するので両端で解いて挟む:

- `h = 0` (断熱) → 最高温度の**上界**
- `h = ∞` (表面が周囲温度に固定) → 最高温度の**下界**

下界 > 上限なら違反 (どれだけ冷やしても超える)、上界 ≤ 上限なら合格
(一切冷えなくても収まる)、挟んだら未定
(`UnresolvedReason::TemperatureUnbracketed { lo_c, hi_c }`)。

#### 実装上の判断

- `transient_step_3d` は**熱源項を持たず、箱の 6 面が Neumann 固定**なので、
  熱源の注入 (`P·dt / (ρ·cp·dx³)`) と形状表面の境界条件は step の合間に
  LOL 側で与える (演算子分離)。断熱側は外側セルを隣接材料セルの値で埋める
  ghost cell 方式で勾配 0 = 流束 0 を作る。
- **単位を型で要求する**: `metres_per_unit` を必須パラメータにした。
  `alice-physics` の材料定数は SI なので、mm で設計した形状にそのまま
  当てると拡散率の効き方が 10⁶ ずれる。
- 内外が確定しないセルは材料として扱う (形状側の誤差は挟んでいない)。
  この限界は `Evidence::Modelled` の model 文字列に明記。
- solver の前提 (立方セル / 各軸 3 セル以上 / CFL で step 数が上限内) を
  満たさない時は**黙って通さず** `ThermalGridUnusable { why }` で未定にする。
- `Evidence` は `Modelled`。実温度場でも陽解法の数値解 + 格子離散化 +
  境界条件の両端しか挟んでいないので証明ではない。したがって
  `Priority::Hard` は名乗れない (`LawSet::thermal_field` は soft)。

#### 決定性

`transient_thermal` は `+ - * /` のみで `mul_add` も超越関数も使っていない
(実測)。IEEE-754 の正確丸め演算だけなので、Fix128 を経由しなくても
**cross-platform で bit-exact**。`thermal_solve_is_bit_reproducible` で固定。

#### `ThermalField` の物理 oracle と法則 oracle (2026-09-29)

期待値は**閉形式**から出しており、実装の出力を pin していない。

`law::evidence_gate_tests` (`physics` feature、5 本):

- `adiabatic_peak_is_bounded_by_the_energy_balance` — 断熱系は熱を失わない
  ので、最高温度は `平均上昇 = P·t/(ρ·cp·V)` 以上、`1 セル集中 = P·t/(ρ·cp·V_cell)`
  以下に必ず入る。さらに熱源セルの**定常超過温度は収束**し、その値は
  連続体の見積もり `P/(6·k·dx)` の 0.6〜1.4 倍に入る (熱伝導率と単位の扱いを固定)
- `no_source_keeps_the_field_at_ambient` — 定数場の Laplacian は 0 (厳密)
- `isothermal_never_exceeds_adiabatic` — 上下界の順序
- `isothermal_saturates_but_adiabatic_keeps_rising` — **等温境界は定常状態を
  持ち、断熱境界は持たない**。大小比較だけでは外側セルを素通しにしても
  通ってしまうため、境界条件の定義的性質をこちらで固定する
- `thermal_solve_is_bit_reproducible`

`tests/analytic_thermal.rs` (4 本) は法則として 3 値が 3 分岐とも出るか、
発熱を増やした時に判定が緩くならないか、Hard を名乗れないか、solver の
前提を満たさない格子で黙って合格しないかを見る。

実装を 3 通り壊して red を実測した: 熱源注入で熱容量を無視すると
エネルギー収支が、断熱の ghost cell を周囲温度にすると上下界の順序が、
**等温境界を無効化すると飽和の test が**落ちる。3 つ目は最初
`isothermal_never_exceeds_adiabatic` では捕まらず (外側セルを素通しにしても
大小は保たれる)、飽和の test を足して塞いだ。

#### 3 法則の解析解 oracle と表面帯の白箱 gate (2026-09-28)

`tests/analytic_law.rs` (17 → 20 本)。この 3 法則は oracle が 1 本も無く、
`law_tests.rs` 側にあるのは**実装の出力を pin した変化検出器**だった。

- `thermal_surface_ratio_must_not_shrink_with_the_field_scale` — 真の表面比を
  角の符号反転で独立に数え、その 95% を閾値にする。場 = 真の距離の球を
  対照に置き、格子 count 自体の問題でないことを切り分ける
- `continuity_must_not_call_a_thin_neck_disconnected`
- `volume_conservation_must_not_flag_a_translation`

3 本とも実装より先に commit し、旧実装に対して red を実測してから置換した。

`law::evidence_gate_tests::surface_band_does_not_depend_on_the_field_scale` —
上の Thermal oracle は**三値化の側だけを pin していて、表面帯の判定基準の
差までは捕まえられなかった** (`|f| < step` に戻しても比の上界が閾値を上回る
ので verdict が動かない、実測)。基準そのものを白箱で固定する gate を別途
置き、壊して red を確認した (上界 0.3087 < 必要 0.3667)。scene は「内部確定
セルが多い」かつ「場の帯が取りこぼす」の両方が要り、薄い `gyroid(1.0, 0.3)`
では内部確定セルが 0 になって測れないので `gyroid(0.6, 1.2)` を使う。

#### 根拠 gate の機械検査 (2026-09-28)

`Constraint::evidence_class` は手で書いた表なので、**実装が実際に返す
`Violation::evidence` と食い違っても誰も気付かない**。gate が形だけ残って
意味を失うのを防ぐため、`law::evidence_gate_tests` 5 本を追加:

- `all_variants_are_classified` — variant を足したら落ちる (分類漏れの検出)
- `hard_is_gated_by_evidence_class` — 10 variant すべてで gate の可否が
  `evidence_class` と一致し、`NotProvable` が対処法を含む
- `modelled_constraints_cannot_produce_hard_violations` — 実際に違反が出る
  形で `has_hard_violations()` / `proven_violations()` が空
- `reported_evidence_never_exceeds_the_declared_class` — 実装が返す根拠が
  申告した class より**強く**なっていない (表が実装から遅れていないか)
- `lawset_convenience_keeps_modelled_laws_soft` — convenience が Hard を
  作り直していない
- `tests/analytic_law.rs::stress_cannot_claim_hard_priority` (16 → 17 本)

gate は書いた直後に壊して red を実測済: `Law::hard` の gate を外すと
`hard_is_gated_by_evidence_class` が、convenience を `Hard` hardcode に戻すと
`lawset_convenience_keeps_modelled_laws_soft` と
`modelled_constraints_cannot_produce_hard_violations` が落ち、
`Law::hard_unchecked` の `debug_assert!` が 3 層目として発火する。

#### 場の勾配と 2 点間到達性を法則として書けるようにする (2026-09-27)

どちらも 3 値 (合格 / 違反 / 未定) がすべて**証明**になっている。「標本で
見つからなかった」を合格に繰り上げないことが、gate として意味を持つ条件。

- **`Constraint::GradientBound { node, max_gradient, probe }`** — 領域上で場の
  勾配が上界を超えないことを検証。距離場の勾配が 1 を超えると場は真の距離
  より大きい値を申告し (`|f(p)| ≤ L · dist(p)`)、sphere tracing が `f(p)` だけ
  進むと面を踏み越える。**合格は `eval_lipschitz` が上界以下という証明**
  (標本を 1 点も見ない)、**違反は上界を超える標本対という証拠**、どちらも出
  なければ `UnresolvedReason::GradientUnwitnessed { claimed, worst_sampled }`。
  標本対は `eval_lipschitz` の保証域 (外部) に合わせ、両端が内部の対は見ない。
- **`Constraint::Reachable { node, from, to }`** — 2 点間の到達性。
  [`Continuity`] が「内部が 1 つながりか」を見るのに対し、こちらは「この 2 点
  が繋がっているか」= **詰みの検出**。セルを区間演算で 3 分類し、**内部と確定
  したセルだけの flood fill で届けば合格** (経路が証拠)、**外部と確定していな
  いセル全部を使っても届かなければ違反** (どんな経路も外部確定セルを通る)、
  その間は `UnresolvedReason::ReachabilityUndecided { undecided_cells }`。
  区間演算に外側丸めが無く包含が真の値域より狭くなる drift (実測 相対
  2.086e-4、`stairs_intersection`) があるため、3 分類は `INTERVAL_SLACK`
  (1.0e-3 × セル対角) の余裕を取って**境界を未定側に倒す** — 合格も違反も
  緩めず、判定できない側に寄せるだけなので健全性は保たれる。
- `LawSet::gradient_bound` / `LawSet::reachable` の convenience 2 本。
- **`tests/test_field_law_oracle.rs`** (10 本) — 2 法則それぞれで 3 値が 3 分岐
  とも出ることを個別に + まとめて 1 本ずつ。未定は「検証器の解像度不足」で
  あって「繋がっていない」ではないので、解像度を上げると未定が合格に変わる
  ことも押さえた。
- **`tests/law_corpus_oracle.rs`** に probe 2 本追加 — (a) 静的上界を上界に
  渡すと corpus のどの construct でも違反が出ない (出たら `eval_lipschitz` の
  主張が破れている、SDF 側 property test と独立な経路での再検査、対象 50+
  construct) (b) 到達不能と「証明」した scene は、判定器と独立な素の点評価に
  よる flood fill で経路が見つかってはいけない (false red 検査)。

#### 判定器の corpus oracle と検出力 gate (2026-09-27)

- **`tests/law_corpus_oracle.rs`** — grammar corpus 全 construct + 深い合成
  fixture (計 244) を **総当たり反証器**と突き合わせる。`analytic_law.rs` が
  手計算できる 16 scene を見るのに対し、こちらは LOL の入口 (`parse_lol`) から
  到達できる形すべてに対して 2 方向を見る:
  - **false green** — 素の点評価 (区間演算を使わない独立実装) が「両方の内部に
    ある点」を実際に見つけたのに、判定器が `all_passed()` (= 証明付き合格) を
    返したら fail。未決定は合格ではないので許容する。
  - **false red** — hard violation を報告したなら、**その報告点で実際に両方が
    負**でなければ fail (落ちた時だけ近傍を総当たりして切り分ける)。
  - あわせて**未決定率を実測して print** する (resolution 4 / 8 / 16)。実測:
    `MinThickness(0.2)` で決着率 87.7 % → 92.2 % → 99.6 %。
  - 初回実行で `flange_mount` の **偽の証明付き合格**を検出した。真因は
    `alice-sdf` の `PolarRepeat` 区間 (`count ≤ 2` で扇形が潰れる) で、
    ALICE-SDF 3.1.1 側で修正済み。
- **`.github/workflows/quality-deep.yml`** (canonical: ALICE-Physics) —
  `cargo-mutants` で判定器 `law.rs` の**検出力**を測り、**生存変異 0 を gate**
  にする。law.rs / 判定器 test を触った PR と週次 + 手動で実行 (1 mutant ≈
  25 s build + 50 s test なので push 毎には回さない)。multi-repo layout では
  `--in-place` が必須 (tree copy で sibling path dep が切れる) なので `-j 1`。
  等価変異は **理由付きで `mutants.toml` に除外**を書く運用にした。
- **`law::core_probe_tests` に 3 本追加** (2026-09-27 の mutants 実測で生き残って
  いた変異を塞ぐ):
  - `gap_exceeds_does_not_clear_a_box_whose_interval_touches_zero` — 区間の下界が
    **厳密に 0.0** (表面に接する) の箱を「離れている」と刈ると、証明していない
    gap を証明済と言う。`> 0.0` → `>= 0.0` の変異 2 件 (a 側 / b 側) を殺す。
  - `contact_upper_bound_radius_includes_the_cell_diagonal` — 探索半径から cell
    対角が落ちると上界を見失う。`(aabb_max − aabb_min)` の `−` を `+` / `/` に
    する変異 2 件を殺す。
  - `contact_upper_bound_only_samples_points_outside_both` — 上界の標本点は両方の
    外側に限る。`fa <= 0.0 || fb <= 0.0` を `&&` にする変異を殺す。

- **`law.rs` に判定器の核の unit test 5 本 (`core_probe_tests`)** — `cargo mutants`
  (433 mutant / 104 missed) の生存変異の精査結果 missed のうち 61 件は sound 化
  対象外の 3 law (`check_continuity` 30 / `check_thermal` 16 /
  `check_volume_conservation` 15、既知) で、残り 24 件が sound 化した 5 law の核に
  あった そのうち **実際に test で殺せた 2 系統** を塞いだ:
  `interval_sign` の `hi < 0.0` → `<= 0.0` (表面ちょうどの箱を内側と断定する偽陽性)
  と `gap_exceeds` の `depth >= BALL_PROBE_DEPTH` → `<` (深さ 0 で即 `return false`)
  後者は **「細分に入る」配置が必須**で、`GridSampler` の cell 境界が
  `aabb_min + k·(extent/resolution)` である以上 resolution を奇数にして中央 cell を
  原点にまたがせる必要がある (配置を 2 回外してから通した)
  残る missed は等価 (`box_children` の `i & 1 != 0` は 8 child 全走で集合不変 等) か
  到達困難 (`probe_ball` の `best` 比較は刈り込みが先に効く / 境界を浮動小数で作れ
  ない) で、理由を `law.rs` の module doc に列挙した `BallProbe` に `Debug` を
  derive (private enum、test の失敗時に返った variant を出すため)
- **`tests/analytic_law.rs` — 法則検証器の解析解 oracle 9 本** (oracle 先行で red 4/7 を確認してから実装): gyroid 板の真の半厚 (平坦点で g ≈ √3·s、ε = 0.05778) / 2 球 union 内部の真の距離 (√0.75) / 球殻 R − r の境界 / 2 球 NonOverlap の侵入深さ上界 / 内球 Containment のはみ出し量 / Contact gap = 0.5 の 3 範囲 / 板 Stress / `InfiniteCone` (区間 EVERYTHING) が unresolved になること / `resolution` 1..8 で verdict 不変
- **`tests/transpiler_naga_validate.rs` — grammar corpus 全構文 + fixture の WGSL / GLSL を naga で parse + validate** (Level 1.5、GPU 不要) 初回実行で alice-sdf 3.0.0 の `Terrain` が WGSL / HLSL に GLSL 構文を直書きし GLSL でも `vnoise` helper 未定義であることを検出 (SDF 側の課題)
- **`tests/gpu_parity.rs` — grammar corpus 全構文 + 深い合成 fixture 7 本を実 GPU で実行して CPU `eval` と突合** (Level 2、Milestone A.4.1) + ci.yml `gpu-parity` job (lavapipe、`ALICE_SDF_REQUIRE_GPU=1`) 初回実行 (Metal) で fixture 7 本は drift ≤ 5e-6、corpus 237 中 235 一致、`Elongate` の CPU (`p − clamp(p, −a, a)`) と shader (`abs(p) − a` + 内部補正) の法則不一致と `Terrain` の WGSL 不正を検出 (いずれも alice-sdf 側)
- `tests/common/corpus.rs` — grammar corpus / fixture / 標本点生成を `emit_roundtrip` / `transpiler_naga_validate` / `gpu_parity` で共有
- **fuzz target `fuzz_lol_emit_parity`** (parse → emit → parse の eval parity + emit 冪等性、strict-eval 8b) fuzz.yml matrix に追加、local 60 s / 1.27M run で crash 0
- ci.yml: `msrv` job (`cargo +1.90 check --workspace --all-targets --all-features`)、`gpu-parity` job

- `docs/LLM_LOL_ROADMAP.md` — 「モデルに LOL を話させる」Track A/B/C の status 表 + benchmark baseline + fail 型 4 + A3 の評価 leakage 注意 (repo 側の単一 status source)
- **`alice-lol-datagen` (新 sibling crate、Track C1)** — 合成 (caption, LOL) pair generator template family 8 種 (`primitive_placed` / `stacked` / `attachment` / `plate_holes` / `transformed` / `intent_program` / `random_tree` / `product_shortcut`) が同じ parameter から LOL text (学習 target、shortcut はそのまま) / `lol_canonical` (`parse → emit` 正規形) / 英日 caption / oracle 点を同時に生成、`Sample::verify` (parse 成功 / emit 冪等 / oracle 点の eval 一致 / `grammar-check` feature で LLM grammar 受理) を通ったものだけ出力 `datagen --n 20000 --seed 42 --families all --out data.jsonl` で **6,500 sample/s、rejected 0**  xorshift64* で決定論、serde 非依存 `llm_bench` baseline の fail 型 4 (translate 欠落 / half 引数 / 合成省略 / Intent 構造) を family 設計で直接狙う 自己検証は実装中に template の bug 2 件 (arch の穴が高すぎる / `repeat_finite` のコピー数は `2·floor(c/2)+1` で常に奇数・原点あり) を検出した
- **`runtime_parser::parse_expr` / `emit::write_node` を `stacker::maybe_grow` で stack 伸長** — stdlib product (`sd_card_holder` 等) は `subtract` を 2,400 段 nest した正当な tree を生成し、`parse_expr` の大 frame × 再帰で 8 MB stack が尽きていた (debug build は red zone 4 MB / 伸長 32 MB) 依存 `stacker = "0.1"` (MIT OR Apache-2.0) 残る深さ依存は `Arc<SdfNode>` の再帰 Drop (alice-sdf 側、2 MB の test thread で overflow、iterative Drop は follow-up)
- **`emit` の可変長 op 平坦化** — `union` / `intersection` / `smooth_union` 等は parser `fold_left` の左結合 2 分木を `union(a, b, c)` に戻す (同 op・同数値引数の左 spine のみ、右側の nested や `k` の違う smooth op は保持) `subtract` は binary のまま (LLM_REFERENCE の「cutter は nest、union でまとめない」規約と整合)
- **`emit::to_lol(&SdfNode) -> Result<String, EmitError>` + `Program::to_lol()` (Track C0)** — `runtime_parser::parse_lol` の逆変換 128 variant を exhaustive match (wildcard なし) で逆写像、LOL 構文のない 7 variant (`IFS` / `SdfSkinning` / `LatticeDeform` / `ProjectiveTransform` / `HeightmapDisplacement` / `SineDisplacement` / `Polygon2D`) は `EmitError::Unsupported` 正規形: 可変長 op は parser の左畳み込み通り 2 分木 (`union(union(a, b), c)`)、数値は `fmt_f32` (整数 `1.0`、`|v| < 1e-6` → `0.0` で stdlib 展開の cos/sin ノイズを吸収)、`rotate` は Euler XYZ 度を 1e-3 度に丸め `(-180, 180]` + `±180 → 180` に正規化 (度↔rad↔Quat 往復の 1 ulp drift と二重表現を固定点化) 出力は LLM grammar (comment なし、whitespace 1 文字) をそのまま通る `tests/emit_roundtrip.rs`: `lol.gbnf` の name bucket から **全 237 SDF construct** に既定引数 snippet を自動生成し `parse → emit → parse` を 64 点 eval parity + emit 冪等性で検証 (parser ⊆ grammar ⊆ emit を CI で固定) + fixture (sword / mug / product shortcut 展開形)
- **`capsule_ab(ax, ay, az, bx, by, bz, r)`** — 任意 2 点 capsule (`SdfNode::Capsule` の一般形) stdlib の SKADIS hook 等が生成する非 Y 対称 capsule を text に書き戻せるように追加 (`capsule(r, h)` は Y 対称の短縮形のまま) grammar `name_7f` + parser + LLM_REFERENCE
- `llm_bench` の出力表示を `Debug` から `Program::to_lol` (正規形 LOL) に変更
- **`lol.gbnf` に product / mechanical / fastener 構文 103 個を追加** (`pen_cup` / `coaster` / `gridfinity_bin` / `gridfinity_bin_ex` (新 `prim_7f`) / `wall_hook` / 12 archetype 3f 群 64 個 / `vesa_mount` / `l_bracket` / `screw_hole` / `heat_set_hole` / `jst_ph_slot` 等) 事案: 2026-08-20 Sprint C で text-to-print の grammar copy と `runtime_parser` には足されたが canonical `lol.gbnf` には upstream されず、mechanical 38 個はどの grammar にも無かった (system prompt は案内しているのに grammar ON だと emit 不能) 新 golden test `grammar_covers_every_runtime_parser_construct` (parser の `"name" =>` arm ⊆ grammar 名、include_str! で source を走査) で再発を CI で検知、`accepts_product_and_mechanical_shortcuts`
- **`alice_lol::LOL_GBNF`** (feature 外の `pub const`、`include_str!("lol.gbnf")`) — 下流 (非公開の pipeline crate → text-to-print 等) が grammar を copy して drift させる運用を廃止するための単一 source `bridge::lol_grammar` も同じ bytes を parse

- **`examples/llm_bench.rs` (A2-3、feature `llm-bridge`)** — LOL 生成品質 benchmark 20 prompt (T1 単体 primitive 5 / T2 合成 5 / T3 変換・修飾 5 / T4 Phase 3 Intent 5) を ChatML system prompt 付きで GGUF に投げ、**oracle** (T1-T3: ALICE-SDF `eval` の点内外判定、T4: `Program.intent` の合成種別 + verb 列 + entity id) で判定 grammar-only (`generate_program_from_prompt`) と think→grammar (`generate_program_thinking`) を同一 prompt で比較、tier 別 pass 率 + JSONL (`--out`、serde 非依存) A3 SFT の効果測定 baseline 用
  - **Baseline (MiniCPM5-2B Q4_K_M、arm64 CPU、prefix budget 800)**: grammar-only **7/20** (T1 3/5 / T2 0/5 / T3 2/5 / T4 2/5、46 s/prompt) vs think→grammar **9/20** (T1 5/5 / T2 1/5 / T3 1/5 / T4 2/5、138 s/prompt) parse は 40/40 (grammar が構文を保証) fail 24 件は全て model の実誤りで型は 4 つ: translate 欠落 (指定座標を無視して原点) / half 引数の誤解 (cylinder half_height に全高、box3d に全寸) / 合成の省略 (mug handle・table 脚・arch subtract・plate 穴を落とす) / Intent 混入・欠落 (幾何 prompt に `program(…, seq(rest(1000)))`、Intent prompt で `entities()` 省略、`par` を `seq`) think は単体 primitive を完全に直すが合成は直らない = 語彙・引数規約の学習不足で A3 SFT の対象
- **`bridge::generate_program_thinking`** (feature `llm-bridge`、alice-llm B-11 `generate_grammar_prefixed` の one-call wrapper) — think-first model が `<think>…</think>` を grammar の外で書いてから LOL を emit、`ThinkingOutput { program, prefix_text, prefix_marker_hit, text, prefix_ms, decode_ms, total_ms }` を返す MiniCPM5-2B 実測: grammar のみは `cylinder(50,100)` (handle 省略)、think ありは `union(cylinder(25,50), translate(25,0,50, rotate(0,90,0, torus(12,4))))` (mug 完全正解) `GrammarGenResult` / `GrammarPrefix` を re-export
- `tests/lol_gbnf_test.rs` — `LLM_REFERENCE.md` の coaster example を verbatim で grammar + parser 両方に通す golden test (reference が示す形 = grammar が受理する形、の drift 検知)
- **Phase 3 Intent text 構文 (A0)** — `runtime_parser::parse_program(&str) -> Program` を追加 `program(<sdf>)` / `program(<sdf>, entities(...))` / `program(<sdf>, entities(...), <intent>)` の 3 形 + 裸 SDF 式 (後方互換 = `Program::sdf_only`) を受理 Intent verb 18 種 (`grasp` / `release` / `catch` / `walk` / `gaze` / `point` / `throw` / `push` / `pull` / `turn` / `align` / `follow` / `avoid` / `rest` / `latent` / `seq` / `par` / `music`) を `IntentNode` field 順の引数で parse、entity id 範囲・整数 slot・latent dim ≥ 4・music 8 byte を parse 時検証 `IntentNode::Rotate` の text verb は SDF transform `rotate` と衝突するため `turn`
- `IntentNode::to_lol()` / `HandSide::as_lol()` — Intent tree → LOL text (parse_program の逆変換、`semantic_hint` は落とす)
- `lol.gbnf` — `root ::= ws (program | expr) ws` に拡張、`program` / `entities` / `intent` rule 群を追加 (`skills/lol-sdf/references/lol.gbnf` も同期)
- `bridge::generate_program_from_prompt` (feature `llm-bridge`) — grammar-constrained decoding → `parse_program` の one-call wrapper
- tests: `tests/program_parser_tests.rs` (11、全 verb parse + round-trip + error) / `tests/lol_gbnf_test.rs` に program / intent golden 3 件追加

### Changed

#### 依存の要求を上げる (`alice-sdf` 6 / `alice-zip` 0.10 / `alice-det-math` 0.5 / `alice-physics` 3.0 / `alice-llm` 2)

- `alice-sdf` `5.1` → `6` (`alice-lol` と `alice-lol-ui`) 6.0.0 は `alice-det-math` 0.5 を要求し、lock の `alice-det-math` の重複 (0.4.0 / 0.5.0) が解消した
- `alice-det-math` `0.4` → `0.5`、`alice-zip` `0.9` → `0.10` (0.10.0 は `alice-det-math` 0.5 を要求する) 測定で値が動いたのは Euler 角 `(π, 0, 0)` の z 成分の符号付き零 1 点のみ `law_id::LOL_SEMANTICS_ID` は先頭の pin が `alice_det_math::SEMANTICS_ID` をそのまま再公開しているので動き、過去の節目の値も再計算した (上の「識別子」)
- `alice-physics` (`physics` feature) `2.0` → `3.0`
- `alice-llm` (`llm-bridge` feature) `1.3.0` → `2` 1.x の要求は path 先の 2.0.0 と合わず workspace の依存解決が失敗していた `llm-bridge` の build と test は 2.0.0 で通る

#### その他

- `scripts/libm_hidden_check.py`: allow を外して clippy を回す処理を、checkout した file でなく build directory 内の作業 tree の複製で行う 途中で止まっても repository の file は変わらない
- `alice-lol-humanoid`: `HumanoidTemplate::from_morphology` の左肘 x 座標を、fma の結果の符号反転でなく符号反転した項の fma で求めるようにした 和が 0 でない所は同じ bit、和がちょうど 0 になる所は符号反転した項の IEEE の和 (両方の項が +0 の時だけ -0) で、target と最適化 level によらず同じ値になる
- `tools/no-outer-fneg-of-fma`: 走査対象を固定の dir 一覧から、root の `Cargo.toml` の workspace member すべての `src` / `tests` / `examples` / `benches` に広げた
- `scripts/raw_minmax_manifest.py`: `raw_minmax.rs` が定義する `pub(crate) fn impl_*` の名前が他の file に現れたら失敗する (直接呼び出し・alias import・関数 pointer で macro と manifest を迂回できた)
- `raw_minmax`: 既存の `pub(crate)` な `raw_max_f32`/`raw_min_f32`/`raw_max_f64` を、呼び出し側 module ごとに private な item を生成する `raw_minmax_here!()` macro に置き換えた どの module が呼んでよいかは `clippy::disallowed_macros` (macro の定義 path を列挙) が compiler 側で強制する: 呼び出す module 自身に理由付きの `#![allow(clippy::disallowed_macros, ...)]` が無ければ clippy error になる `scripts/raw_minmax_manifest.py` は file ごとの呼び出し回数でなく、どの module が authorized か (どの helper を生成しているか) を追跡するようになった
- `scripts/disallowed_methods_allow_reasons.py`: `test-probe-alternative:` prefix を `#[cfg(test)] mod { }` の中 (または `tests/` 配下) でしか名乗れないようにし、`raw-helper:` を `alice-lol/src/raw_minmax.rs` 以外の file では名乗れないようにした (これまでは reason の文字列が正しい prefix で始まっていれば、実際の配置を見ずに通していた) 内側の `#![allow(...)]` (module 全体を覆う inner attribute) の libm 検査 scope も、次の statement までではなく file の終端まで広げた 検査対象の正規表現にも bare な関数参照 (`.fold(acc, f32::sin)`) と完全修飾呼び出し (`<f32>::cos(x)`) を追加した
- CI / preflight に `scripts/libm_hidden_check.py` を追加した `clippy::disallowed_methods` の allow を全部外して clippy を再実行し、`src/` scope (`cargo clippy --lib`、`#[cfg(test)]`/`tests/` は対象外) に libm 呼び出し (`sin`/`cos`/`tan`/`atan`/`exp`/`ln`/`log`/`powf` 等) が allow の下に隠れていないかを型 level で検査する (`f32`/`f64` の `max`/`min` は対象外、既存の `nonzero-const:`/`both-abs:`/`int-cast:` class の方で個別に審査済)
- `stdlib::hardsurface::{pattern_sdf, skadis_sdf}` の 27 箇所と `alice-lol-ui::layout::grid` の 1 箇所、`tests/analytic_hardsurface.rs` の oracle 1 箇所で、`mul_add` 呼び出し結果全体を negate する形 (`-(a.mul_add(b, c))`) を演算子を negate する形 (`a.mul_add(-b, -c)`) に書き換えた (`scripts/no_outer_fneg_of_fma.py` / `tools/no-outer-fneg-of-fma` が検出する禁止形、`angle::quat_from_euler_xyz` の既出の修正と同形) この書き換えで、該当箇所が厳密に 0 へ cancellation する入力に限り結果の符号が変わりうる (負の値を negate した零から、negate した演算子の和としての零へ、`IEEE 754` の round-to-nearest 既定に揃える) `alice-lol-datagen` の生成物以外に該当 8 関数の bit-exact digest / golden は無く (geometry-digest harness の対象外)、`tests/raw_fma_negation_lattice.rs` で該当する恒等式を直接 pin した
- CI: `scripts/fuzz_runs.py` が sanitizer の報告 (`==N==ERROR: AddressSanitizer` / LeakSanitizer の `SUMMARY: AddressSanitizer: … leaked`) を crash と読まず、`Done N runs` の行があれば ok としていた crash の pattern を `^==\d+== ?ERROR: |^SUMMARY: (?:libFuzzer|\w+Sanitizer)|panicked at ` に広げ、ASan / LSan / UBSan の行の試験を足した
- CI: `scripts/doc_numbers.py` を足した (docs job の 3 OS と `scripts/preflight.sh`) 文書が書く件数を `<!-- num: KEY -->73` の印で書き、`scripts/doc_numbers.toml` が KEY ごとに数える元 (`syntax_table.rs` の group、enum の variant、`#[test]` の数、追跡中の file の数、文書の表の行数、それらの和と差) と、その印が隣に置かれるべき名詞を決める 検査器が数え直して比べ、名詞の違う印 (数が偶然同じでも) は fail 印の無い件数は `71 primitives` / `128 SdfNode variants` / `71-primitive` / `Primitives (71)` / `Primitives: 71` / `(124 total)` / 名詞の行の表の数 / `71 個の primitive` / `primitive は 71 種類` / `5種` / 数詞 (`seventy-one`、`五種`) の形で拾い、理由つきの許可か、過去の記録であることを示す `<!-- snapshot: 日付, 何か -->` が無ければ fail (`Phase 2` のような序数、1 は件数として扱わない) 時間・速度・大きさ・行数・倍率の計測値は `<!-- measured: 日付, 測り方 -->` が要る (`≤` / `未満` / `200+` は上限・目標で計測値でない) 全数を名乗る表は行数が元の件数と一致することを見る 比較 0 件の類 (理由つきの `[not_applicable]` を除く)、どの印も使わない元、何にも当たらない許可、0 件を数える元はどれも fail 検査器は repo の事実を持たず、他の repo は設定 file と CI の 1 step で使える
- CI: `scripts/readme_sync.py` の version 検査は README に版の記述が無いことを見るようにした (これまでは `alice-lol = "X"` の行が caret 互換かを見ており、README に該当行が無いので比較 0 件のまま通っていた) README の全行を比べ、`alice-lol = "0.4"` のような記述は現在の版でも fail (次の公開で古くなるため)
- 文書の件数をコードに合わせた: `LLM_REFERENCE.md` (見出しの `79 constructs` → 言語全体 125 / stdlib 込み 237、Primitives 27 → 73 (表は主なもの)、Modifiers 19 → 20 で表に無かった `sweep_bezier` の行を足した) / `SPEC.md` (primitive 71 → 73、Constraint 8 → 11 で §9.3 に `GradientBound` / `Reachable` / `ThermalField` の行を足した、IntentNode 16 → 18 で §9.4 に `LatentIntent` / `Music` を足した、law_tests 11 → 38) / `skills/lol-sdf/SKILL.md` と `references/syntax.md` (124 / 71 / laws 3 → 文法 237 (125 + stdlib 112) / 73 / Constraint 11) / `docs/LLM_LOL_ROADMAP.md` (`SdfNode` 128 → 130) / `docs/HUMANOID_TEMPLATE_DESIGN.md` / `LLM_PRINT_PROMPT.md` の図から古い件数を外した 履歴の記録 (commit ごとの件数、日付つきの snapshot、計画) は理由を書いて許可した さらに `skills/lol-sdf/SKILL.md` の件数表 (124 / 71 / laws 3 → 125 (stdlib 込み 237) / 73 / Constraint 11、stdlib の行を足した) と `124-construct` の参照 2 箇所、`docs/CI_TIMEOUTS.md` の Test の matrix 数、README の verdict 数を印つきにし、`LLM_REFERENCE.md` の JSON / LOL 比較の見出しから例と合わない行数を外した
- `alice-lol-datagen` の生成速度を測り直した: README の「≈ 5,000 samples/s」と roadmap の「≈6,500 samples/s」が食い違っていた release build で 20,000 件を 8 回生成し、1 core で 40,000〜75,000 samples/s (中央値 53,000、機械の load average が約 45 の状態) 両方を「≈ 50,000 samples/s single-thread」にして測り方を併記した 他の計測値 (3MF の大きさ、三角形数、decoding の時間) には記録した commit と日付を併記した
- CI: `scripts/workflow_concurrency.py` に、全 job が 1 台の self-hosted runner で走る workflow の例外を足した (ref ごとの group で待機を 1 本に保つことを、理由の comment がある時だけ認める、main の走行中の run を取り消さない規則はそのまま) この repo の workflow には該当が無い ALICE-SDF / ALICE-DetMath と同じ内容の検査器に揃え、試験を 7 本足した
- `fuzz.yml` / `conformance.yml` / `grid-teeth-check.yml` の `on.push` から `paths` を外し、`changes` job (`scripts/changed_paths.py decide`) が実行の要否を決める GitHub の `paths` は branch を作る push では repo に新しい commit だけを比べるので、既に別の ref にある SHA で `ci/**` branch を作ると差分が空になり workflow が走らなかった 新しい branch と force push は `merge-base(origin/main)..after`、それ以外の push は `before..after` (main も同じ)、pull request は `base...head` で比べ、schedule と手動実行は常に走る git の失敗・merge-base が無い・`before` に届かない・新しい branch で差分が空のときは走らせる (理由を log と job summary に出す) pattern は `.github/paths/<workflow>.txt` の 1 箇所に置き、`pull_request` の `paths` と一致することを `changed_paths.py sync` が検査する (main 以外の branch の push に `paths` を持つ workflow も fail) 各 workflow の最後の `gate` job は、run=true なら重い job の成功を、run=false ならその skip を求める 判定器の試験 `scripts/test_changed_paths.py` は一時 repo で新しい branch・同じ SHA の双子・force push・追加の push・対象外の path を確かめ、docs job と `scripts/preflight.sh` で走る file 名は `git diff -z --name-only --no-renames` で NUL 区切りに読み (tab・引用符・改行を含む名前を git が引用符で囲んでも pattern が外れない、改名は元と先の両方を比べる)、log には JSON で escape して `::stop-commands::` の内側に出す (file 名が workflow command として読まれない) `Gate` job は required status check にしない (`pull_request` には `paths` が残るので、対象の path に触れない pull request では run が無く、check が pending のまま残る)
- `conformance/TASK.md` に law file の読み方の規則を足した (参照実装と Rust の監査の読み手が同じ答えを返すことを、同じ law file を少しずつ変えて 191 件比べ、一致したもの): `law` の行は読まない (law の名前は file 名) / 監査の law は注記を除き両端の空白を除いた行がちょうど `kind audit` であるもの (`kind  audit`・tab・`kind Audit`・`kind audits`・`kind audit x` は違い、自前の law file なら未知の law) / 表に無い keyword の行 (`source`・`oracle`) は監査の block の外では読まない / `x-` の宣言の外では語の間は空白か tab の並びでよく、`begin audit` と `end audit` だけは空白 1 つ / 監査の law の `input` の行は読まない (単位も range も効かない) / range の key は `x-input` の行が宣言したときだけ測られる 量の法則については、corpus の生成器と参照実装が既に決めている点を書いた: `x-piece` の law は `tolerance` の行がある名前を全部返す / `x-list` の要素の 1 つでも `x-range` の外なら要求全体を拒否し、空の list ではその範囲は成り立ち出力は空の list、他の入力の範囲は list によらず掛かる 決まっていない点は「Not specified (do not rely on it)」の節に問いとして並べた (`x-reduce` / `x-output` / `x-step fixed` の `=` の後の文、`tolerance` を program が評価するか、simulation の出力と状態の結び付き、時刻に依る `x-ode`、simulation の閉形式が有限でない時、自前の量の法則の law file から reader が何を読むか (今は `kind audit` の行が無い自前の law file は未知の law なので、読むのは監査の law file だけ)) probe 14 件 (読み方の規則、どれも Rust の例と参照実装の両方で走る) と corpus の vector 1 件 (`terminal_velocity_quadratic_drag` の空の `t`、他に範囲外の `m` と空の `t` の組を案の 1 つにした) 規則に反する読み手の写し 10 本 (`kind audit` で始まる行を受け付けるものを含む)と、空の list・`x-piece` の出力を変えた写し 3 本は、どれも probe か corpus で落ちる corpus は 392 件 (`conformance.yml` の `MIN_VECTORS` を 392 に上げた)
- **Behavior change:** `can_rack` / `phone_dock` / `tape_dispenser` の傾斜角 field と `rotate(x, y, z, ...)` の各成分を、`sin`/`cos` に渡す前に `alice_lol::angle::canon_angle_deg` (下の Fixed 参照) で reduce するようになった 度数が `(-180, 180]` の範囲内の値は bit 一致で変わらない (`-180` だけは `+180` に揃う、従来の emit の正規形と同じ) それ以外 (`|度数| > 180`) は reduce した値を使うため、reduce 前との差は ulp 単位で生じうる (例: `720` 近辺や `360` 超の値) `emit` 側の挙動 (角度を 1e-3 度に丸めて text にする正規化) はこの変更で触れていない
- **Breaking:** `gyroid` / `schwarz_p` / `diamond_surface` / `neovius` / `lidinoid` / `iwp` / `frd` / `fischer_koch_s` / `pmy` の `scale` field (`lattice_infill` / `diamond_infill` / `schwarz_infill` の lattice scale も同じ field) は有限かつ `0.0` より大きい値でなければならず (subnormal を含め、正の有限値ならどれだけ小さくても受理される)、`thickness` は有限でなければならない これまでは制約が無く、`0.0` / `-0.0` / 負値 / `NaN` / `±inf` もそのまま受理していた
- **Breaking:** 上記の制約を、`.lol` text の実行時 parser だけでなく、この 9 node 型を組み立てる他の入口にも適用した: `lol!` compile-time macro (literal な scale/thickness は `compile_error!`、`{expr}`/変数キャプチャは実行時 panic) と `stdlib::hardsurface::reinforcement::gyroid_infill` (実行時 panic、この crate の他の infallible builder と同じ `# Panics` 規約) これまではどちらも制約が無く、`lol!` 経由で組んだ degenerate な node は 1 度 emit して再度 parse するまで壊れたことが見えなかった (emit は常にこの 9 node 型の正準形 `gyroid(...)` 等で書くため、別構文で作った node も同じ round-trip 不整合に到達した)
- **Breaking:** `fmt_f32` (`SdfNode` の `emit`、`IntentNode::to_lol` 共通) は全有限値 (`-0.0` を含む) の shortest round-trip text を書くようになった これまでは絶対値 1e-6 未満の値を符号ごと `0.0` に丸めていた (`ellipsoid(5e-7,...)` の eval が丸めの前後で約 1.0 → 約 1.73 に変わる実測、`-0.0` の符号消失は別項の TPMS クラッシュを参照) 見た目に出る影響: これまで `0.0` と印字していた箇所が、値によっては `-0.0` や指数表記 (`5e-7` 等) になる (`stdlib::hardsurface::mount::profile_2020`/`profile_3030`/`profile_extrusion` が出す T スロット config の一部の座標など、意味の無い符号・残差は計算している側で `+ 0.0` して消したため変わらない、意味のある値は faithful に出る)
- **Breaking:** `SdfNode::Rotate` の `emit` 出力を、Euler 度への decompose (`rotate(x, y, z, child)`) から、exact quaternion 形 (`rotate_q(x, y, z, w, child)`) に変更した `rotate(x, y, z, child)` は入力構文として引き続き有効 (内部で `Quat` を構築する点は変わらない) が、`emit` は常に `rotate_q` で書く (`rotate` で作った回転を含め、`Rotate` は全て) 旧 Euler decompose は往復のたびに最大 1e-4 ulp 程度ずれ得たため、round-trip の判定を eval parity (許容 1e-4) でしか取れなかった (`tests/emit_roundtrip.rs` の既存コメント) `rotate_q` は bit-exact round-trip する `rotate_q` の `x`/`y`/`z`/`w` は有限かつ `|q|^2 - 1| <= 8 * f32::EPSILON` (単位長から `quat_from_euler_xyz` 自身の実測最大偏差 `4.7139432e-7` に約 2 倍の余裕を見た値) でなければならず、外れた値は `.lol` text / `lol!` macro (literal は `compile_error!`、captured は実行時 panic) のどちらでも拒否される (受理した値は正規化せずそのまま保持、`checked_rotation_quat`) `rotate(x, y, z, child)` の Euler→`Quat` 変換は `glam::Quat::from_euler` (platform の libm 依存で architecture ごとに bit が変わりうる) から `alice_lol::angle::quat_from_euler_xyz` (`alice_det_math::sin_cos` ベース、決定論的) に置き換えた `rotate_q` は値を 8 桁前後の有効数字まで区別するため、手で書いた少数桁の literal はほぼ必ず拒否される (`rotate(x, y, z)` 度数形の方が手書きに向く、拒否 message 自体にもこの案内を追加した) 単位四元数の各成分への変換で生じる符号無しの `-0.0` (恒等回転・単軸回転の一部の成分) はそのまま faithful に出る (回転としての意味は無い残差、エラーではない)
- **Breaking:** `alice-lol` の `stdlib` が直接組み立てる `SdfNode::Rotate` (`can_rack` の傾斜、`skadis_*`/`mug`/`fastener`/`pattern_sdf` 内の軸回転、計 18 箇所) も、`glam::Quat::from_rotation_x`/`_y`/`_z` (platform の libm 依存) から `alice_lol::angle::quat_from_rotation_x`/`_y`/`_z` (`alice_det_math::sin_cos` ベース、決定論的) に置き換えた 旧 emit は角度を 1e-3 度に丸めていたためこの経路の architecture 依存が隠れていたが、`rotate_q` の faithful emit はその差を隠さない (`can_rack` の傾斜 sweep で 1,803 件中 30 件、w 成分が 1 ulp 前後 arm64/x86_64 で分かれる実測が、今回の切替の根拠) 値そのものも変わる (旧 `glam::Quat::from_euler`/`from_rotation_*` との差は実測スイープで最大 `3.80 * f32::EPSILON`、角度 triple の 75.6% で何らかの差が生じる) ので、この stdlib 経由で組んだ `Rotate` の厳密値に依存する既存コードがあれば再検証が要る (`tests/emit_roundtrip.rs` の `can_rack`/`phone_dock`/`tape_dispenser` 系 test は値そのものでなく idempotence/agreement を見るため影響なし、`LOL_SEMANTICS_ID`/`law_id` の pin は audit 判定順序・研究式の意味論・上流 crate の fingerprint だけを folding しており `Rotate` の角度計算を含まないため、`tests/law_id_oracle.rs` 29 件を含め変更なしで全て green と実測確認済)
- `to_lol` (`SdfNode` の `emit`) は `Rotate` の quaternion が unit length でない時 `EmitError::NonUnitRotation` を返すようになった (新規 variant、`EmitError` は `Eq` を derive しなくなった、`f32` field を持つため) これまでは `.lol` text / `lol!` macro経由の `Rotate` だけ `checked_rotation_quat` で検査され、Rust コードで直接 `SdfNode::Rotate { rotation, .. }` を組んだ非 unit な quaternion は検査されないまま `rotate_q(...)` として書き出され、その text 自身を再度 parse すると拒否される (`parse(emit(n)) == n` を破る) 状態だった emit 側にも同じ契約を適用し、書く前に拒否するよう修正

#### `alice-zip` の要求を `0.8` から `0.9` に上げる

- 0.9.0 の破壊的変更は Python package・libalice・container の読み方で、この crate が使う `law` (`IngestPolicy` / `Provenance` / `ResidualStats` / `ValidRange` / `SignalLaw` / `LAW_ID_DOMAIN`) は 0.8.0 から変わっていない (`src/law.rs` の差分なし)
- `law_id::LOL_SEMANTICS_ID` と監査 Law の識別子は不変

#### `alice-sdf` の要求を `5.0` から `5.1` に上げ、`alice-det-math` を 1 版にした

- `alice-lol` と `alice-lol-ui` の `alice-sdf` の要求を `5.0` → `5.1` `alice-sdf` 5.0.0 は `alice-det-math` `^0.3.1` を、5.1.0 は `^0.4` を要求する `5.0` の要求では lock が 5.0.0 を解決し、`alice-det-math` 0.3.2 と 0.4.0 が 1 つの build に link されていた (同じ超越関数が 2 通りに評価されうる)
- `Cargo.lock` の `alice-det-math` は 0.4.0 の 1 版になり、`scripts/lock-duplicates-baseline.txt` の行を消した (ラチェットの解消)
- 同じ更新で lock の `alice-physics` は 2.0.0 → 2.1.0 (要求 `2.0` の範囲内)

#### 監査 Law の証拠・成立範囲・期待値の読み方を固定する (2026-10-09)

- **挙動変更:** `audit_law` の `evidence` は有限で 0 より大きい数だけを証拠と読む これまでは `0 でない` を証拠としていたので、負の数・NaN・±∞ が証拠として通っていた 今後はどれも `Verdict::NoEvidence` になる
- **挙動変更:** 成立範囲 (`range`) は集合として比べる `Measurements::with_range` と `parse_law` の `range` 行はどちらも昇順に並べて重複を除く (同じ並び順の key を持つ `1.0` と `1-0` は文字列で順を決める) これまでは重複を残していたので、同じ集合に重複があると `Verdict::ParameterUpdate` になっていた 今後は `Verdict::Supports`
- **挙動変更:** `expect` の実測が有限でない (NaN・±∞) 時は測られていないのと同じに読み `Verdict::Undecided` を返す これまでは NaN が `(NaN - v).abs() > tol` が false になるので `Verdict::Supports` に、±∞ は `Verdict::Breaks` になっていた
- 移行: 影響を受けるのは、件数に負の数を渡して「測った」ことを表していた呼び出し側、成立範囲の重複の数に意味を持たせていた呼び出し側、期待値に NaN・±∞ を渡していた呼び出し側 前者は件数を 0 より大きい数で渡す (測れていないなら 0 か値を渡さない) 2 つ目は重複の数を別の数の量 (`with_number`) で渡し、`expect` で判定する 3 つ目は計算できなかった量を渡さない (測れていない扱いで `Undecided`) Law の text に重複を書いていた場合は、重複を除いた Law と同じ Law になる (`AuditLaw` も識別子も一致)
- `law_id::audit_verdict_order_fingerprint` に 3 case (証拠が -1 / 成立範囲に重複 / 期待値の実測が NaN) を足した 既存の 4 case はどの読み方でも同じ判定を出すので、足さないと読み方を変えても pin が動かない
- 再記録: 判定順序の pin `49769f9b…` → `14e30eaa…`、`law_id::LOL_SEMANTICS_ID` `673481121a…` → `bc2befdc…` (上の 3 case が判定の並びを変えたため) 監査 Law の識別子はすべて変わる 旧値は `tests/law_id_oracle.rs` に名前つきの定数で残し、新旧が違うことを試験する
- 公開済の識別子は変わらない `alice-lol` 0.4.0 は未公開で、crates.io の最新は 0.3.0 (`law_id` を持たない)
- 試験: `alice-lol/tests/audit_law_semantics.rs` (`scripts/law_tests.sh` と変異試験の対象に追加)

#### `alice-zip` の要求を 0.8 に上げる (2026-10-09)

- `alice-zip = "0.7"` → `"0.8"` 上流の 0.8.0 は残差の容器と既定 encoder を変える破壊的変更だが、この crate が使うのは `law::{IngestPolicy, Provenance, ResidualStats, ValidRange, SignalLaw, LAW_ID_DOMAIN}` だけなので経路外
- `law_id::LOL_SEMANTICS_ID` は不変 (保存した Law の識別子はずれない)

#### `export_formats` example — 出力形式の入口を production 経路に繋ぐ (2026-10-09)

- `lol_to_3mf` / `lol_to_fbx` / `node_to_fbx` / `PrintConfig::ultra` は `src` / `tests` / `examples` から呼び出しが 0 件で、壊れても気付けない状態だった
- 同じ mesh を STL / 3MF / FBX に書き、書かれた file 側から面数を数え直して突き合わせる (STL は `84 + 50n` byte / 3MF は非圧縮の `<triangle ` を byte 検索)

#### 配線ガードが `Type::method` の修飾子を所有型と突き合わせる (2026-10-09)

- method は `Type::name` で修飾された参照だけがその型の member を配線済にする 別の型の同名 method は配線済にならない
- `.name(` の呼び出しは型を特定できないので従来どおり配線済に倒す (偽陽性より偽陰性の方針は変えない)
- 厳格化で真の未配線 4 件が露出した (呼び出しが `#[cfg(test)]` 内か doc comment だけだったもの) baseline に記録済

#### `readme_sync` が example の一覧を検査する (2026-10-09)

- `alice-lol/examples/*.rs` の集合と両 README の Example 表の行を双方向で突合する (表に無い example / 実在しない行 / ディレクトリ自体の不在をそれぞれ名指しで落とす)
- 入れた時点で 13 example が両 README の表から落ちていたので、同じ commit で表に追加した

#### **Breaking:** pattern registry の 2 つの名前を内容に合わせて改名

公開していない姉妹 crate の名前を含んでいた 2 項目を、何を表すかで名付け直した

- `CertificationSource::BambooSimulation` → `CertificationSource::SimulationOnly`
- `LolPattern` の正典の種類を表す field を `LolPattern.canonical_kind` に改名 (旧名は別 crate の名前を前に付けていた)

`canonical_kind` は値の意味も変わっている: 以前は非公開 crate 内の file path を持っていたが、
canonical 実装の種別 (`"python generator"` / `"rust generator"`) を持つ
`certifications.yaml` の `certified_by` の値も新しい名前に合わせた

#### `alice-det-math` 0.4 へ追従

`alice-lol` の `alice-det-math` の要求を `0.3.2` から `0.4` に上げた
法則を保存・復元する経路 (`alice-zip` 0.7 / `alice-physics` 2.0) が既に `^0.4` を要求しているので、
`research_law` が法則を評価する時の超越関数と、保存した法則を復元する時の超越関数が同じ世代になる
`research_law` が使うのは `sin64` / `cos64` / `exp64` / `ln64` / `sqrt64` / `powf64` で、0.4 でも同じ名前と signature
`tests/research_law_bit_exact.rs` (22 本) は評価結果が `alice-det-math` の関数と bit 一致することを固定しており、
上げた後も同じ 22 本が通る
`scripts/lock-duplicates-baseline.txt` の `alice-det-math` の行は残る 残る `^0.3` 要求は `alice-sdf` (`^0.3.1`) だけで、
0.3 系の最新が 0.3.2 なので解決結果の版の組は `0.3.2 0.4.0` のまま変わらない

#### `alice-physics` 2.0 へ追従

**Breaking:** `alice-lol` と `alice-world-auditor` の `alice-physics` の要求を `1.0` から `2.0` に上げた (どちらも `physics` feature の optional dep)
`physics` feature を使い `alice-physics` 1.x を pin している利用者は 2.0 へ上げる必要がある
`.github/workflows/fuzz.yml` が optional path dep に作る stub の版も `2.0.0` に合わせた (stub の版が要求を外すと resolve 段で全 job が落ちる)
2.0.0 の破壊的変更 (`#[non_exhaustive]` の一括付与と enum の variant 追加) に当たる呼び出しは無く、`cargo build --features physics --all-targets` と `cargo test --features physics` はどちらも通る
要求を上げるまでは `^1.0` が sibling の 2.0.0 に一致せず、cargo を使う job が resolve 段で落ちていた

#### `alice-zip` 0.7 へ追従

`alice-lol` の `alice-zip` の要求を `0.6` から `0.7` に上げた `0.7` は配列の再構成法則を `f64` で積んで返り値で 1 度だけ `f32` に丸める形に替えており、`generators` の返す bit が下位で変わる
`alice-lol` は `alice_zip::law` の型 (`SignalLaw` / `IngestPolicy` / `Provenance` / `ResidualStats` / `ValidRange`) だけを使い `generators` を呼んでいないので、`research_law` の挙動は変わらない
要求を上げるまでは `0.6` と `0.7` のどちらでも解決できない状態だった (`^0.6` に `0.7.0` が一致しない)

#### `alice-sdf` 5.0 へ追従 (破壊的)

`alice-lol` / `alice-lol-ui` の `alice-sdf` の要求を `4.0.0` から `5.0` に上げた
`alice-lol` が再 export している `Vec3x8` から、`alice-sdf` 5.0 で消えた method 12 件 (`zero` / `length` / `length_squared` / `normalize` / `dot` / `abs` / `max_zero` / `max` / `min` / `clamp` / `max_component` / `min_component`) が無くなる
移行: field (`x` / `y` / `z` は `wide::f32x8`) に `wide` の演算を掛ける (例 `v.length()` は `(v.x * v.x + v.y * v.y + v.z * v.z).sqrt()`)
本 crate 内に 5.0 で変わった API の利用は無く、code の変更は無い

#### `alice-zip` 0.6 へ追従

`alice-lol` の `alice-zip` の要求を `0.5.1` から `0.6` に上げた (本 crate が使うのは `research_law` が再 export する `law` の型だけで、code の変更は無い)

#### `alice-world-auditor`: Phase 5 の oracle を `alice-physics` の XPBD 速度の修正に追従

`alice-physics` の XPBD は、拘束も接触も動かさなかった body の線速度を予測速度のまま保つようになった (位置差からの再導出をやめた)
これに合わせて `tests/phase5_verdict_oracles.rs` の 3 件を更新

- 正負の impulse が同数の行動列では速度が厳密に `0` になる dyadic でない 537 frame の scene は位置だけが target を外れる
  (`ReplayMismatch`、`at_rest == true`) として前提を書き直した
- dyadic でない行動列 (`a = 5, dt = 1/60`、target [0.9, 1.1]、51 frame) は再生結果が target 内で速度 `0` になり `Proven` を返す
  `Proven` の根拠は再生結果で、dyadic な `a*dt` / `dt` は十分条件の 1 つにすぎない この scene を `Proven` の oracle に変更した
- 「target 内だが動いている」場合の `Undecided` は、goal 軸以外の初速度 (`v.y = 1/64`) を持つ dyadic な scene で閉形式から検査する
- overflow する substep では範囲内の速度が保たれるため、旧 scene では最終状態が goal を満たさなくなった
  位置だけの goal で、1 substep 進んだ位置が target 内に残る scene に置き換え、`Undecided(Overflow)` を検査する
- `audit` の doc と crate README の `Proven` の十分条件を「重力 0、goal 軸以外の初速度 0」に改め、十分条件であって必要条件ではないことを明記した

#### `research_law` を `alice-det-math` で評価

- 超越関数 (`exp` / `ln` / `sqrt` / `sin` / `cos` / 非整数の冪) を `alice-det-math` 0.3.2 の f64 関数で評価し、整数の冪と単位の倍率は下位 bit からの繰り返し 2 乗で計算する ⇒ 同じ法則と条件はどの platform でも同じ bit を返す (`tests/research_law_bit_exact.rs`)
- `alice-zip` の下限を `law` module を含む 0.5.1 に上げた

#### README を書き直し、`README.ja.md` を `README_JP.md` に改名

英日で同じ節構成 (向き不向き / インストール / 使用例 / 位置づけ / 構文 / 幾何法則 / 研究 Law / crate / feature / example / MSRV / ビルドとテスト / 関連 crate / ライセンス) にした
使用例は crate doc の doctest と同一 (doctest は `ignore` を外してコンパイル・実行する形に変更)
構文表はグループごとに parser の名前の一覧と一致させ、`terrain` と `capsule_ab` の記載漏れを解消した
検査されていない件数・版数・日付つきの見出し・非公開 repository への言及を削除した `research_law` の節に、
超越関数を `alice-det-math` の `f64` 関数で評価して全プラットフォームで bit 一致にすることを記載
`alice-lol` の crates.io 向け README を root の README.md に変更し、内容が古くなっていた `alice-lol/README.md` を削除

#### コメントと文書の表記を整理

コメント・workflow・文書から内部の記録名・機器名・home directory の path を除き、技術的な内容は残した
個人のローカル設定ファイルの ignore を `.gitignore` から外した (各 clone の `.git/info/exclude` で扱う)
`scripts/wiring_guard.py` は隠しディレクトリを一律に走査対象から外す
CHANGELOG の `[Unreleased]` を Keep a Changelog の分類ごとに 1 つへまとめ、各項目の見出しを `####` にした


#### CI: `ALICE-Zip` を sibling として checkout

`alice-lol` を build する job (ci / fuzz / quality-deep / security-audit) で `ext-sakamoro/ALICE-Zip` を `ALICE-Zip` に checkout する

#### `alice-world-auditor`: example `plan_rest_to_rest` を `audit` 経由に変更

dyadic な scene (`a = 4, dt = 1/64`) で `Proven` 640 frame、既定 config (damping 0.99 / substeps 8) で `Undecided` になる両方を出力し assert する
`plan` の挙動は変えていない (探索部を内部関数に切り出して `audit` と共有) `plan` の `Ok(Optimal)` は整数格子上の主張で、engine 上の成立は検査しない
旨を doc に明記

#### 残差を場の値から実距離にする (2026-09-28)

`NonOverlap` / `Containment` の**判定**は符号だけを見るので 0.4.0 で健全に
なっていたが、**報告される残差は場の値のまま**だった。場の値は距離ではない
ので「侵入深さ」「はみ出し量」を名乗れず、`top_violations` の順位も
信用できなかった。

- `NonOverlap` の残差を `max(fa, fb)` から、証拠の点から**浅い方の表面までの
  実距離** (`probe_ball` の交点を二分探索で締めた上界) に変更。実測: 半径 1 の
  2 球 (中心 ±0.5) の union の原点で、場は −0.5 だが真の侵入深さは 0.866 —
  **42% 浅く報告していた**。
- `Containment` の残差を `−outer` から、証拠の点から outer の表面までの
  実距離に変更。実測: 半径 2 の 2 球 (中心 0 と 3) の intersection の外側で、
  場は 1.6458 だが真のはみ出し量は 2.0 — **18% 小さく報告していた**。
- `surface_distance` を追加 (private)。`probe_ball` を半径を倍にしながら
  呼ぶ。上限は検査 AABB の対角と**場の値の 16 倍**の大きい方 — 検査範囲を
  1 セルに絞った使い方だと AABB の対角が表面まで届かないため。

**残る制約**: 証拠の点を選ぶ順位付けには引き続き場の値を使う (安いため)。
報告される残差は実距離だが、同一法則内で「どの証拠を報告するか」の選択は
場の値順のままなので、場が大きく歪む形状では最悪点と報告点がずれうる。
また形状が八分木の葉 (`BALL_PROBE_DEPTH = 4`) より薄いと `probe_ball` が
点標本で跨げず距離を決められないため、その場合のみ場の値に戻す。

#### 残り 3 法則を三値化し、場の値の距離への流用をやめる (2026-09-28)

`Thermal` / `Continuity` / `VolumeConservation` は `check_one` の dispatch で
`unresolved: None` が literal 固定され、戻り値の型 (`Option<Violation>`) が
**三値を表現できなかった**。0.4.0 の「判定不能を合格にしない」原則がこの 3 つ
だけ効いておらず、`LawReport::all_passed()` が証明なしで `true` を返していた。

合わせて、**合格側の嘘** も 3 件潰した。違反の検出が健全でも、満たしている
形状を違反と断言すれば gate としては同じく壊れる。

- **`Thermal`** — 表面近傍を `|f(center)| < step` で取っていた。これは **場の値を
  表面までの距離として流用** しており、場が真の距離を過大申告する node
  (TPMS は 1.7〜7.0 倍) では帯がその分痩せ、表面セルを取りこぼして比を
  過小評価する。実測: `gyroid(1.0, 0.3)` は真の表面比 1.5615 (角の符号反転 =
  中間値定理で独立計算) に対し、閾値 1.4834 で違反と断言していた。
  場の値を使わず区間演算の三分類だけで比を上下から挟む方式に置換。
- **`Continuity`** — **セル中心の点標本だけ** で内部 mask を作っていたため、
  格子より細い接続 (首 / 薄板) は中心が 1 つも内部に落ちず、繋がっている
  形状を分離と断言していた。実測: 半径 0.1 の首で繋いだ 2 球を res 8 / 16 /
  24 のどれでも「分離」と報告。`Reachable` と同じ区間演算の三分類に移した。
  違反は「外部確定でないセル全部を使っても届かない」= 分離の証明。
- **`VolumeConservation`** — セル中心の count は、どの中心が内側に落ちるかで
  動く。実測: **体積が厳密に保存される平行移動**に対し res=8 shift=0.25 で
  12.5% の差を申告していた。セルごとの占有割合の上下界から
  `V_after − V_before` を挟む方式に置換。未定セルを一律 ±1 にすると向きが
  決まっている場合まで両振れ扱いになって検出力を落とすので、符号の組合せ
  ごとに寄与の上下界を取る。
- `UnresolvedReason` に `SurfaceRatioUnbracketed { lo, hi }` /
  `VolumeUnbracketed { lo, hi }` を追加 (`#[non_exhaustive]` なので非破壊)。

**挙動の変化**: `volume_conservation_identity` 相当 (同一 SDF) が **合格から
未定に変わる**。0.4.0 は点標本で差 0 を得ていたが、それは「たまたま同じ中心が
拾われた」だけで体積一致の証明ではない (同じ数え方が平行移動には 12% を
申告する)。区間で数えると内外が確定しないセルが内部確定セルより多く、
相対差が許容 5% を下回ることを**この解像度では証明できない**。格子 count で
5% を示すには殻 / 体積比を 5% 未満にする必要があり、比は O(1/n) でしか
縮まないので、実用解像度では未定が既定になる。検証器の後退ではなく、
元々できていなかったことが見えた形。

#### 証明のない法則に `Priority::Hard` を名乗らせない (2026-09-28、breaking)

検証器が「違反である」と言う時の裏付けには強さの差がある。0.4.0 まで、
**格子解像度に依存した推定が証明と同じ重み (`Priority::Hard`) で報告** されて
いた。`Stress` / `Thermal` / `Continuity` / `VolumeConservation` の 4 つが
これに当たり、しかも `LawSet` の convenience がその 4 つで `Hard` を
hardcode していたため、**推定を Hard 以外で積む導線が存在しなかった**。

物理 backend (`alice-physics`) を繋いでもこの区別は消えない。「モデルである」
ことと「モデルが良い」ことは別の話なので、根拠の種類を型で持たせる。

- **`Evidence` を追加** (`Proved` / `Witnessed` / `Modelled { model }`、
  `#[non_exhaustive]`、検証器が構築し利用側は読むだけ)。`Proved` は区間演算の
  包含による証明 (標本の取り方に依存しない)、`Witnessed` は中間値定理 / 点評価
  で実際に見つけた反例、`Modelled` は推定。質的な差は **前 2 つと `Modelled`
  の間だけ** で、そこが gate になる (`Evidence::is_proof`)。
- **`Constraint::evidence_class()` / `Constraint::name()` を追加**。
  `Reachable` = `Proved` / `NonOverlap`・`Containment`・`MinThickness`・
  `Contact`・`GradientBound` = `Witnessed` / `Stress`・`Thermal`・`Continuity`・
  `VolumeConservation` = `Modelled`。
- **`Law::hard` が `Result<Self, NotProvable>` を返す** (breaking)。モデル推定
  の制約には `NotProvable { constraint, model }` を返す。**黙って `Soft` に
  降格させない** — 降格を検証器が決めると「証明なしの Hard 違反」が別の形で
  復活するので、呼び出し側に選ばせる。`LawSet::hard` も同じ。
- **`Violation::evidence` を追加** (breaking)。`evidence_class` が「その制約が
  返せる最強の根拠」なのに対し、こちらは **その 1 件が実際に何に依ったか**。
  同じ `Contact` でも干渉は `Witnessed`、離れすぎ (`gap_exceeds` の区間証明)
  は `Proved` になる。
- **`LawSet` convenience の引数と優先度が変わった** (breaking)。
  `stress` / `thermal` / `continuity` / `volume_conservation` は `weight: f32`
  を取り `Soft` で積む。`contact` / `gradient_bound` / `reachable` は `Hard`
  のまま (gate を通す必要がないので内部の infallible 経路を使う)。
- **`LawReport::proven_violations()` を追加** — `Priority` と直交する軸で、
  モデル推定でなく証明 / 反例に裏付けられた違反だけを返す。
- **`format_report` が `basis=proved|witnessed|modelled` を出す**。`Modelled`
  は `model:` 行で **何を仮定したか** まで出す (読み手が重みを判断できない
  報告にしない)。
- `Stress` の model 文字列に、要求値 `force × min_thickness_factor` が無次元の
  heuristic で材料 / 断面係数 / 降伏応力を持たないことを明記。`Thermal` には
  表面帯の判定が `|f| < step` = **場の値の距離への流用** であることを明記
  (TPMS では場が真の距離の 1.7〜7.0 倍)。

移行: `Law::hard(n, c)` → 証明 / 反例つきなら `?` か `.expect(..)`、
`Stress` 等は `Law::soft(n, weight, c)`。`LawSet::stress(n, node, ..)` →
`LawSet::stress(n, weight, node, ..)`。

#### alice-sdf 4.0.0 追従 (2026-09-28)

- **`alice-sdf` 要件 `3.0.0` → `4.0.0`** — 4.0.0 は計量そのものを値にする 2 node と場の主張を測る 2 API を追加し、`SdfNode` / `OpCode` を `#[non_exhaustive]` にした 外部 crate からの wildcard なし `match` は `E0004` になるので `emit::write_node_inner` に `MetricBall` / `MetricBlend` の arm と wildcard arm を追加 (未知 variant は黙って捨てず `EmitError::Unsupported` として報告する)
- **`law::interval_sign` の unit test を `Interval { lo, hi }` の struct literal 構築に変更** — alice-sdf 4.0 から `Interval::new` が外側丸め (`next_down` / `next_up`) を掛けるので、`new(0.0, 1.0)` の lo は 0 のわずか下になる すると「lo が厳密に 0 なら外側と断定する」という**検査対象そのものの性質**が測れなくなる (答えが `None` に化ける) ので、境界を動かさない構築に寄せた
- `Cargo.lock` / `fuzz/Cargo.lock` — `alice-sdf` 4.0.0 / `alice-det-math` 0.3.1 に更新

#### breaking: 法則検証器が場の値を距離として使わなくなった (0.4.0)
- **距離依存 5 variant (`MinThickness` / `Stress` / `NonOverlap` / `Containment` / `Contact`) を Lipschitz 非依存の三値判定に置換** — 旧実装は `sdf_eval` の返り値を距離として使っていたので、TPMS (場が距離を √3〜7 倍に過大申告) では 0.058 の薄壁を 0.1 と読んで合格させ、union の内部 (場が過小) では 0.87 の肉厚を 0.5 と読んで不合格にし、格子より薄い重なり / はみ出しは標本点をすり抜けていた (セルフレビュー 2026-09-16 § 4「検証器が嘘をつく」) 新実装は `alice_sdf::interval::eval_interval` (区間演算) で「箱に表面なし」を **証明**、点評価の符号変化 (中間値定理) で「表面まで ≤ |p − q|」の **証拠** (二分探索で締めた上界) を取り、八分木深さ `BALL_PROBE_DEPTH = 4` で決められなかった標本点は **unresolved** として報告する 違反の検出は健全 (偽陽性なし)、合格は標本点ごとの証明
- **`LawReport` に `unresolved: Vec<Unresolved>` を追加、`all_passed()` は「違反なし かつ 判定不能なし」に変更** (silent 合格の廃止、struct literal で `LawReport` を組んでいる下流は field 追加で breaking) 新 API: `LawReport::has_unresolved()` / `Unresolved { law_name, priority, point, region, reason }` / `UnresolvedReason` (`SurfaceProximity { radius }` / `SignUndecided` / `GapUnbracketed { upper }`、`#[non_exhaustive]`) / `format_report` に `[UNDECIDED]` 行
- `Contact` の residual: 近すぎは `上界 − min_distance`、遠すぎは `max_distance − 上界` (上界を取れなければ `−∞`)、gap > m の証明は各 cell を m/2 広げた箱の区間で行う (中点が検査 AABB 内にある前提)

- **`rust-version = "1.90"` を全 workspace crate に宣言** — clippy `incompatible_msrv` が `from_f32_snap` 等の const fn で `f32::round` (const 化 1.90) と `Vec::is_empty` (1.87) を指摘、1.85 (alice-sdf の MSRV) を宣言すると偽 MSRV になる 下流 (Manga / Foundry / Print / Kinematics 1.92.0、pipeline / LLM 1.98.1) の toolchain pin は全て上回る `cargo +1.90.0 check --workspace --all-targets --all-features` 通過
- **ci.yml clippy を `-D warnings -D clippy::pedantic -D clippy::nursery` + `--workspace --all-targets --all-features` に昇格** (旧: lib のみ `--features llm-bridge` で `-W`) 昇格に伴い example 2 本の raw string hash / doc backtick を修正
- ci.yml の manifest-only stub (`alice-physics` 空 lib + 参照されていない Codec / Streaming / Cache / Foundry) を real `ALICE-Physics` checkout に置換 (`--all-features` で `physics` feature が実 compile されるため)
- `alice-sdf` 要件 `2.0.0` → `3.0.0` (`ShaderLang` seal のみ breaking、LOL は trait を実装していない)

- **clippy pedantic + nursery を workspace `--all-targets` で 0 warning に** (`e51e3c7` 機械適用 1160 → 532、`cefd9ed` 手修正 532 → 0) — `runtime_parser` の f32→u32 cast 56 箇所を `lol_u32` 単一 audit 点に集約 (per-site allow 8 個撤去)、`law` の grid index を符号なし演算 (`checked_sub` / `then_some` / `abs_diff`) に、`laser_pattern` の cast を `cell_count` / `cell_center` helper に集約 + 固定間隔 hatch を整数 index 刻みに、`pattern_sdf` の u32→f32 100 箇所を `n_f32` に集約 数値は `mul_add` (fused、単一丸め) と hatch の `d0 + i·spacing` (累積加算廃止) のみ変化、CI matrix 3 set の test 全 green 残す allow は理由付きのみ (`similar_names` = 幾何寸法の慣習命名 / `while_float` = 可変 step / demo example の `too_many_lines` 等)
- **`lol.gbnf` の whitespace を token 間 1 文字 (`ws ::= [ \t\r\n]?`) に制限 + `//` line comment を除外** (LLM 経路 grammar を runtime lexer より厳格化、grammar ⊂ parser) 無限 `ws` も rambling channel で、comment 除去後に MiniCPM5-2B が `\t` × 41 を連発した (evidence `03_*.log`) ため 1 文字に制限、以後は `cylinder(50,100)` で正しく final → EOS (evidence `05_*.log`、mask max 14 ms/step) comment 状態は `noteol*` でほぼ全 char を受理するため alice-llm B-10 token-trie mask が vocab 全走査に退化 (MiniCPM5-2B 実測 0.5-1 s/step) し、model も comment に思考を書き続けて本体を出さない (`// mug body` `// torus handle` … 48 token で本体ゼロ) 除外後は同 prompt で mask avg 5 ms/step、forward 律速  `parse_lol` / `parse_program` は comment を従来通り受理 (人間の `.lol` file は無傷) golden test `accepts_line_comments` → `rejects_line_comments`、`accepts_whitespace_and_newlines` → `accepts_single_whitespace_rejects_runs`、`sword.lol` golden は whitespace collapse して照合、`skills/lol-sdf/references/lol.gbnf` 同期、`LLM_REFERENCE.md`: Syntax Rules に rule 7 (comment / indent 禁止) 追加、LOL code block 7 箇所の `//` comment を prose に移動、LOL block 16 箇所の indent 除去 (model に grammar が弾く形を教えない、数式 / Rust block は対象外)

- `alice-physics` optional dependency requirement `0.14.0-preview.4` → `1.0` (alice-physics 1.0.0 stable、2026-09-14) `physics` feature は 1.0 API で clippy clean CI stub も 1.0.0 に追従
- `rust-toolchain.toml` pin `1.92.0` → `1.98.1` (6 release 遅れで `cargo-semver-checks@latest` の MSRV に追い抜かれていた)、`cargo-semver-checks` を `0.50.0` に明示 pin

### Fixed

- `scripts/no_outer_fneg_of_fma.py` (fma-guard の regex 版、副検査): 文字列 literal 内の `\` + 改行 (Rust の line continuation、長い文字列を複数行にまたぐ時の escape) を、comment / string を空白に潰す前処理が 2 文字分の escape として改行ごと飲み込んでいた その時点から file 末尾までの全ての検出行番号が 1 行ずつずれる (実際に `tests/raw_fma_negation_lattice.rs` の自分自身の assert メッセージでこのずれが出た) line continuation の `\` だけは改行を保持するよう特別扱いして修正、回帰 test 追加 (mutation teeth: 修正を revert すると red になることを手動確認)
- `build.rs` が `Cargo.lock` を manifest dir の祖先 directory から探す仮定を持っており、本 workspace の構造や `scripts/registry_consumer.sh` の使い捨て workspace では偶然成立していたが、実際の crates.io consumer (registry の展開先と project root が無関係な subtree) では成立せずビルドが panic していた Cargo.lock を読む / `rustc --version` を実行するロジックを `build.rs` から削除し、`alice-lol/src/angle.rs` の `#[cfg(test)]` 専用 test に移した (この crate 自身の `cargo test` でしか compile / 実行されないため、downstream consumer には一切影響しない) `scripts/registry_consumer.sh` に、Cargo.lock が祖先に存在しない隔離 directory から依存する新しい検証を追加した
- `can_rack` / `phone_dock` / `tape_dispenser` の傾斜角 field と `rotate(x, y, z, ...)` の各成分が、`sin`/`cos` に直接渡る前に reduce されずに `.to_radians()` に渡っていた 度数の絶対値が大きい時 (例: `1e9`)、`sin`/`cos` は巨大な radian 引数で正しい reduction を保証しないため、意図した回転と数十度ズレた回転が作られていた (`fuzz_lol_emit_parity` が検出した `can_rack(71,9,1e9)` のクラッシュ) `alice_lol::angle::canon_angle_deg` (`%` = fmod、IEEE754 で exact) で reduce してから `.to_radians()` に渡すよう修正
- `examples/audit_conformance.rs` は `kind audit` の行を、注記 (`#` から行末) を除き、LF だけで分けた行で見る これまでは注記を除く前に比べていたので、`kind audit # note` や `kind audit#note` と書いた監査の law file を未知の law (exit 2) にしていた (参照実装と `conformance/TASK.md` の「`#` から行末までは注記」とも、同じ crate の `audit_law_from_file` とも違っていた) probe 2 件 (`kind audit # …` と `kind audit#…` は supports) `scripts/line_split_guard.py` は この example も LF だけで行を分けていることを検査する
- `gyroid` / `schwarz_p` / `diamond_surface` / `neovius` / `lidinoid` / `iwp` / `frd` / `fischer_koch_s` / `pmy` は内部で `d.abs() / scale` を計算するため、`scale` が `0.0` / `-0.0` の時 eval が `±inf` になっていた さらに `emit` の数値正規化は近傍の値 (絶対値 1e-6 未満) を符号ごと `0.0` に丸めるため、`-0.0` を渡した tree と、それを 1 度 emit して再度 parse した tree は `scale` の符号だけが異なり、`eval` が `-inf` と `inf` の 2 通りに分かれていた (`fuzz_lol_emit_parity` が検出した `lidinoid(-0.0,1e8)` のクラッシュ) 上記の breaking change で `scale`/`thickness` を境界で検査するよう修正
- `lol!` compile-time macro が `f32` の範囲を超える数値 literal (`gyroid`/`sphere` 等、この DSL の文法全体のどの数値位置でも) で proc-macro 自体を panic させていた (`syn::LitFloat::base10_parse::<f32>()` を直接呼んでおり、範囲外の値で `Err` でなく panic を返す) `f64` として一度 parse してから非有限を通常の parse error として拒否するよう修正、この crate 自身の実行時 text lexer が同じ超過をすでに refuse している形に揃えた
- `fmt_f32` の近傍 0 丸めは、上記の TPMS 9 primitive 以外にも同じ「emit が値を変えてしまう」欠陥の根本原因だった (`blobby_cross` / `terrain` / `ellipsoid` / `parabola_segment` / `helix` / `uneven_capsule` / `columns_intersection` / `surface_roughness` の計 17 件、`tests/degenerate_parity.rs` の一括 grid で検出) 上記の breaking change (全有限値の faithful round-trip) で全て解消 `capsule` (短縮形判定) と可変長 op の merge (`union(union(a,b),c)` を平坦化する判定) も同じ丸めに依存していたため、別途 exact 判定に改めた (前者は座標の `== 0.0`、後者は引数の `to_bits()` 一致、どちらも符号無し零は等価なまま)
- `stdlib::hardsurface::{skadis_sdf, pattern_sdf, fastener, joint, mount}` と `law::material_fraction` は centerline / 傾斜 / テーパー角を組み立てる際、platform の `sin`/`cos`/`tan`/`atan2` を直接呼んでいた release では LLVM が build 機の libm で値を定数畳み込みする一方 debug は実行時に呼ぶため、同じ `.lol` から `skadis_hook_s()` / `skadis_hook_j()` の mesh bytes が debug と release で異なっていた `alice_det_math` 経由に route し、`clippy.toml` に `disallowed-methods` (f32/f64 の超越関数) を追加して再発を防ぐ
- `angle::quat_from_euler_xyz` の `y` 成分は、exact cancellation (`y` 入力が `±0.0`) で debug と release が異なる符号の零を返していた fma の呼び出し結果全体を negate する形 (`-(a.mul_add(b, c))`) が `rustc` の instruction selection で `opt-level>=1` にのみ `fnmadd` 命令へ canonicalize され、signed zero の扱いが `opt-level=0` と食い違うため fma の演算子を negate する形 (`(-a).mul_add(b, -c)`) に書き換え、両 profile で `+0.0` に揃えた 同じ形を禁止する検査器 (`scripts/no_outer_fneg_of_fma.py`) を追加

#### 利用者の text で panic しない、書いた text は必ず読み戻せる (fuzz の crash 3 件)

`fuzz.yml` の実行 step が失敗を無視する設定だったので、fuzz が見つけた crash が CI では成功として表示されていた (main の直近 4 run で 4 target 中 2〜4 target が crash) 見つかった crash の根を直す

- `skadis_panel(-130, 4, 4031)` が panic した: 角の半径を `clamp(0, size / 2)` で丸めており、一辺が負だと上限が下限より小さくなる (0.3.0 の後に入った寸法の修正で生じ、公開版には無い) parser は一辺が 0 以下なら parse error を返し、`skadis_panel_sdf` は一辺が 0 以下でも panic しない
- 桁あふれの literal が ±∞ として読まれ (0.3.0 以前でも発生)、`to_lol` が `inf` と書き、書いた text が読み戻せなかった parser は有限でない literal を拒み、`to_lol` は有限でない数を書かずに `EmitError::NonFinite` を返す (stdlib の構成で有限の引数から ±∞ が出る場合も)
- `to_lol` が 2 つの書き方の選択 (`capsule` / `capsule_ab`、可変長 op の平坦化) を丸める前の値で行い、`1e-30` のように 0 と書かれる値で書いた text を読み戻すと別の形になっていた (書く値で選ぶ)
- `fuzz.yml`: 実行 step は失敗を無視しない (crash で red、artifact を上げて error を出す) `scripts/fuzz_runs.py` が libFuzzer の log から target ごとの実行回数と crash を読み、crash も 1 回も走らなかった run も red にし、target / runs / 秒 / 結果を job summary に出す `scripts/test_fuzz_runs.py` (6 本、CI 実物の log の形) 変異 6 件で red
- 往復の一致判定が、両方 +∞ に評価される field (`capped_torus(5.1e23, 1, 748)`) を不一致としていた (`inf - inf` は NaN) 判定を `alice_lol::parity::agrees` 1 つにし (同じ bit / 両方 NaN / 両方有限で許容差内、∞ は同符号の ∞ とだけ一致)、fuzz target と `tests/emit_roundtrip.rs` が使う 許容差を有限の値だけに掛けるので、これまでの判定が `inf` と `-inf` を一致としていた穴も閉じる (表の試験 17 行、変異 3 件で red)
- fuzz の crash 入力 4 件を `fuzz/seeds/<target>/` に置き、`fuzz.yml` は毎回それを読む
- 量の法則の評価は途中の値も全て有限 (overflow・負の数の `ln` / `sqrt`・0 除算・`inf - inf` は `{"rejected": "non-finite value"}`、IEEE なら有限に戻る `1/exp(1000)` も拒否) を `conformance/TASK.md` に契約として書いた Rust (`research_law`) は以前からこの規則で評価しており、`LOL_SEMANTICS_ID` は動かない 参照実装は例外 (`OverflowError` / `ValueError` / `ZeroDivisionError`) と有限でない出力をこの拒否にし (監査は対象外)、corpus の生成器は double で途中の値を確かめて範囲内の拒否 vector を作る (`scripts/law_corners.py` の `finite_in_double`、`let` の桁あふれで生成器が落ちていた穴も閉じる) 範囲の内側だけで溢れる law `laws/spike/finite_evaluation_probe.law` (`y = 1/exp(1000 sin(x))`) と probe 2 件、`tests/finite_evaluation_rule.rs` (law file と probe を読み、参照実装の値と一致)、`conformance/test_ref_finite.py`、`scripts/test_law_corners.py` の演算ごとの試験 既存の law の corpus 369 件は変わらない 変異 (参照実装 4・生成器 4・Rust 1) で red
- CI に `conformance.yml` (ubuntu、`conformance/**` / `laws/**` / `scripts/law_*.py` の変更で走る): mpmath を入れ、`score.sh --kind reader` で corpus の生成・角の被覆・参照実装の採点・probe を通しで走らせ、`controls.sh` も走らせる corpus の件数には下限 (`MIN_VECTORS`、391) を置き、`gen_corpus.py --min-vectors` が下回れば fail (0 件は常に fail) preflight の full も同じ (これまで corpus と controls は手で走らせていた)
- 有限かどうかの境目の近くでは判定が libm の丸めに依る (macOS の `sin` は `x = 0.7891896992570689` で正しい丸めより 1 ulp 上で、参照実装は拒否、Rust (alice-det-math) は受理) 参照実装は初等関数 (`exp` / `sin` / `cos` / `atan2` / 非整数の冪) を mpmath 60 桁から 1 回丸めて求め (正しい丸め、platform に依らない)、four_bar の距離は law のとおり `sqrt(dx*dx + dy*dy)` (`math.hypot` とは末尾の bit が違う入力があり、ビット単位の試験で固定) 両方の境目の ±41 ulp (166 点) の判定を `conformance/finite_probe_crossings.json` に置き、参照実装と Rust の試験がどちらも一致を確かめる (libm の `sin` に戻す変異で red) alice-det-math は正しく丸めない (決定論的で誤差は約 1 ulp 以内、`powf64` は |y| ≤ 8 で 13 ulp 以内): 判定が一致するのは境目から 64 ulp 離すからで、この 166 点は採点しない帯の中にある TASK.md: 式は書かれたとおり (順序どおり、融合演算なし) に評価する、初等関数の値を 64 ulp 動かすと判定が変わる request は採点しない (実装に正しい丸めは求めない) 生成器はその帯の vector を作らず (`law_corners.near_a_finiteness_crossing`)、試験は probe が帯の外にあることを確かめる CI の docs gates と preflight は `conformance/requirements.txt` (mpmath) を入れる (preflight は `target/conformance-venv`)
- `alice_lol::parity::agrees` の許容差は 2 つの値の大きい方で測る (引数の順に依らない) 表の全行を両方の順で確かめる
- 途中の値は丸めて定義域に戻さない: `conformance/TASK.md` の「丸めの残差は定義域の境界にしてよい」を削り、負の根号は大きさに依らず有限でない (拒否) とした (どちらの参照実装も丸めていなかった) `four_bar_rocker_angle` は範囲内で到達する: Grashof の余裕が約 1e-13 の入力で `across` の根号の中が double で -1.8e-12 (正確には +1.2e-12) この入力を vector (生成器が double の規則から拒否と導く) と probe に置き、Rust の試験も拒否を確かめる 丸める実装はこの vector で落ちる
- `conformance/TASK.md` に、別々の実装が独自に決めていた点を規則として書いた: `rejected` の理由の文は比べない / 欠けた入力 (exit 2) は他の入力の検査より先に決まり、key があれば値の型が違っても欠けていない (拒否) / 同じ名前の `x-input` と `x-metric` (request の key は入力、同名の量はその導出値) / 空の list 入力は空の list 出力 / 出力の `-0` と `0` は同じ数 / `x-reduce` の打ち切りは実装の選択で検査されない / 実装は種類を宣言する (`static`: 与えられた law file のための program、`reader`: 実行時に law file を読む program で読み方の規則に従う) reader は law file を環境変数 `LOL_LAW_DIR` の `<名前>.law` から読み、file が無い law は未知の law (exit 2) 採点の script は全ての request に `LOL_LAW_DIR` を渡す (`--law-dir`、`score.sh` は `LAWS`) `check_probes.py` と `score.sh` は `--kind static|reader` を必須で取り (既定は無い)、`static` は自前の law file を渡す probe を飛ばして件数を出す (`conformance/test_check_probes.py`、reader が飛ばす・static が飛ばさない・種類を省ける の変異で red) 参照実装は欠けた入力を law file の `input` 行から先に確かめる (これまでは手書きの law ごとの読む順で、欠けた入力より拒否が先になる law があった) 生成器は各量の法則に「先頭の入力が text、末尾の入力が欠けている」request (exit 2) と空の `x-list` の vector を足す (391 件、参照実装は全て通る) probe 2 件
- `x-at-least` の下限は監査の前に掛かり、`evidence` と `expect` の両方が下限を適用した値を見る (測られていない量は測られた 0 になる) probe 3 件 (evidence、expect、測られていない量)、参照実装と Rust が一致
- `tests/finite_numbers.rs` (6 本): crash 入力、literal の範囲、`NonFinite`、書き方の選択、grammar の全 construct の数を 13 種の値 (0、±1e30、±3e38、5e-7 ほか) に置き換えた入力で「読めたものは有限で書かれ、読み戻すと同じ text」(4,000 件以上を確かめ、拒否 (`NonFinite`) が 1 件以上あることも確かめる) 変異 7 件で red

#### crate の package に license の text が入っていなかった

- `alice-lol` 0.3.0 と `alice-lol-macro` 0.2.0 の package は license の text を 1 つも含んでいなかった (license の file は repository の root にあり、package は crate の directory の file だけを含む) `alice-lol` 0.4.0 / `alice-lol-macro` 0.3.0 からは各 crate の directory に `LICENSE-APACHE` / `NOTICE` / `TRADEMARK_NOTICE` を置き、`scripts/license_check.py --package` が package の一覧で確かめる

#### `alice-lol-macro` 0.3.0: 公開版の macro が生成する code を `alice-sdf` 5.x と利用側の crate に合わせる

- 0.2.0 の `taper` は `SdfNode::Taper { child, factor }` の struct literal を生成していた `alice-sdf` 5.x の `Taper` は field `reach` を持つので、公開版の 0.2.0 で `taper(..)` を書くと compile できない 0.3.0 は `SdfNode::taper(child, factor)` を呼ぶ (この変更は 0.2.0 の後に入っていたが、版を上げずに残っていた)
- 0.2.0 は 4 つの keyword (`rect2d` / `segment2d` / `rounded_rect2d` / `sweep_bezier`) で `::glam::Vec2` を生成していた `glam` に直接依存していない crate では compile できない (`alice-lol` 自身の試験は `alice-lol` が `glam` に依存するので通っていた) 0.3.0 は `::alice_lol::Vec2` を生成し、`alice-lol` は `Vec2` を再公開する (`pub use glam::{EulerRot, Quat, Vec2, Vec3}`、追加のみ)
- `alice-lol` の `alice-lol-macro` の要求を `0.2.0` → `0.3.0` 公開の順は macro 0.3.0 → `alice-lol` 0.4.0

#### 修復が mesh の位相を変えても採られていた (2026-10-09)

- **Behavior change:** `print_export::node_to_mesh` の破壊的修復 (退化除去 / 頂点統合 / 重複面除去) は、修復の前後で **`χ` が等しく、孤立頂点が増えない**時だけ採る 従来の条件 (境界 edge + 非多様体 edge が増えない) は残す
- `χ` は index から参照される頂点だけで数える (孤立頂点は位相に寄与しない) 孤立頂点は「どの index からも指されない頂点」
- 従来は gyroid (bounds ±2.0) の res 64 / scale 2.0・2.5・3.0 で修復が採られ、境界 edge を 3 / 18 / 30 本減らす代わりに三角形を 3,179 / 3,102 / 5,182 本落とし、`χ` を −20→−39 / −34→−58 / −106→−127 に変えていた (scale 3.0 は孤立頂点 6 個も残した) この 3 件は却下され、出力は同位置頂点の統合だけを掛けた mesh になる
- gyroid の res 32 / 64 / 128 × scale 0.5〜4.0 の 21 件のうち残り 18 件と、閉じた形状 (球 / トーラス) の出力は変わらない
- 小さな手組みの mesh で `χ` と孤立頂点の数え方、gate の 3 条件がそれぞれ単独で効くことを単体 test で固定した

#### 面積 0 の三角形が export に残っていた (2026-10-09)

- **Behavior change:** `print_export::node_to_mesh` は同じ位置に落ちた頂点を統合してから、畳まれて面積 0 になった三角形を落とす 出力の三角形数と頂点数がその分だけ減る (slicer は面積 0 の facet を拒否する)
- marching cubes は格子の辺ごとに 1 頂点を作るので、格子点が表面ちょうどに載ると複数の辺の頂点が同じ位置に重なる 統合は `f32` の bit 完全一致だけで行う (距離で溶接すると別の位置を巻き込んで非多様体 edge が出る)
- 水密性は不変 (境界 edge 0 / 非多様体 edge 0 / `χ` は変わらない) 畳む対象が無い形状では出力が 1 byte も変わらない
- 畳む規模が格子と一緒に増えることを `octahedron(1.0)` の res 32〜256 で固定した (res に依らず定数しか畳まない実装を捕まえる)

#### `hardsurface::{mount, skadis_sdf}` の出来上がりの形の欠陥 11 件 (2026-10-02)

`cavity` / `mount` / `skadis_sdf` に閉形式 / 文書の寸法と突き合わせる oracle 35 本を足し、`eval` の符号変化の二分法で出来上がりの形を測ったところ、
`cavity` は全項目が正しく (穴の半径・位置・±5mm の余裕・blind の底・皿の 90 度円錐)、`mount` / `skadis_sdf` に欠陥が見つかった 既存の単体 test には
修正前の誤った値をそのまま固定したもの (`skadis_peg_dimensions_match_pipeline_spec` の内側寸法、`bracket_l` の `k == R`) があったので、出来上がりの形を測る形に直した

**`mount`**
- `rack_shelf`: ALICE-SDF の `RepeatFinite` は「`count` 個のセルを `±count/2` にクランプ」するので `notch_count` をそのまま渡すと
  完全な穴 3 個 + 位置のずれた半端な穴 2 個 (n=3) になっていた `2 * notch_count` を渡して `2n + 1` 個にした
- `skadis_peg_compat(5.0)`: 実寸 9.8 x 20 x 10 を 4.8 x 15 x 5 に (`RoundedBox` の外寸は `half_extents + round_radius`、角丸は最小の半寸法で頭打ち)
- `bracket_l` の fillet: `SmoothUnion` の `k` に R を渡していて、角から対角線上の面までの距離が円弧の 85% だった `k = (4 - 2√2)·R` に直した
- `profile_2020` / `profile_3030`: 断面が 4 つの連結成分 (バラバラの角ブロック) に分かれ (2020)、T スロットの首が設計の半分だった
  スロットの寸法を供給元の寸法表に合わせ (開口 6.0、首 1.8、全深さ 6.1、空洞幅 11)、空洞を 45 度の斜壁で底へ狭まる台形にして対角にリブを残し、
  開口を表面に一致させた (`PROFILE_SLOT_*` を追加)  旧定数 `T_SLOT_2020_*` (首 5 + 空洞 6 = 11mm) は 20 mm 角に収まらなかった
  `joint::t_slot_2020` は変更していない

**`skadis_sdf`**
- `skadis_panel_sdf`: X / Z の外寸が `size + 2R` (±155) だったのを `size` (±150) に (mount の peg と同じ `RoundedBox` の誤解)
- peg 穴の千鳥格子: 端の余白 (`SKADIS_EDGE_MARGIN` 20mm) の内側に出る穴 (x または z が +140 の 13 個) と、穴の格子が左右非対称な点を、
  使用可能範囲 `|中心| <= size/2 - 余白` に入る添字だけを並べて直した
- `skadis_container_sdf`: 底厚 1.1mm (仕様 1.6mm) を直し、背面ペグを 1 個から 2 個 (x = ±20) にして、背面の裏側へ板厚 5mm 突き出すよう向きを直した
  (peg は X 方向に伸びるのに背面は Z 方向で、回転が無く 2.5mm しか出なかった)
- `skadis_shelf_sdf`: 背面ペグの向きを同様に直した (2.4mm → 板厚 5mm 突き出す)
- `capsule_polyline_sdf` (hook L / J / S と elastic cord): 3D の `Capsule` 管 (断面が直径 2R の円、`hook_width` は管より狭くしか効かず幅 8 の hook が直径 7 の管)
  から、Z 軸の円柱を edge の向きに `Elongate` した平らな帯 (面内 2R x Z 方向 `hook_width`、端は面内で丸い) に直した
  (pipeline の `LineString.buffer(R)` + 押出に相当)
- 変異 47 種 (cavity / mount / skadis の既存実装 31 種と、修正側 16 種) が red になることを実測した

#### `roblox_export` の 3 プリセットが水密でなく三角形上限を守れなかった (2026-10-02)

`roblox_export` は test が 1 本も無く、CI の test matrix にも feature `roblox` を有効にする entry が無かった
閉形式の oracle (`tests/analytic_roblox_export.rs`、17 本) を足して `sphere(1.0)` を測ったところ 3 件の欠陥が見つかった

- **水密でない**: `MeshRepair::repair_all(&mesh, 5e-3)` を固定の絶対値で呼んでいた (cell 幅の 7〜11% で、`print_export` が
  2026-09-30 に直したのと同型) 境界エッジ 39 / 90 / 39  `print_export::node_to_mesh` (許容量は cell 幅比、水密な mesh には
  破壊的操作を掛けない) に任せる形にした
- **三角形上限を守れない**: `estimate_resolution` の経験則 (res 128 で約 2 万三角形) が実測 (約 3.5 万) と合わず、
  accessory 7183 (上限 4000) / meshpart 17962 (上限 10000)  経験則をやめ、粗い試し (32) で三角形数を見積もって
  上限に収まる最大の解像度へ進み、超えていれば解像度を単調に下げる (下限 16) 実測は accessory 3632 / meshpart 9512
- **preview が accessory と同一**: preview の解像度 64 が自動推定 57 に潰されて accessory と同じ mesh だった
  preview の解像度上限を 32 にした (2312 三角形)  `RobloxConfig::resolution` は上限として扱う
- doc の「制約違反時に警告をログ出力」は実装に無かったので、実態 (`RobloxExportStats::validation` に載る) に直した
- CI: `--features roblox` の test matrix entry と preflight の step を追加した (これまでこのモジュールの test は CI で 0 件実行)
- 既知の限界 (未対応): 既定 bounds (±2) より大きい形状は黙って切られ、開いた mesh になる (doc の使用例の帽子も該当)

#### 3D プリント出力の水密性と安全法則の緩み 4 件を直した (2026-10-01)

**`print_export` の修復が水密な mesh を壊していた**

`MeshRepair::repair_all(&mesh, 5e-3)` を無条件に掛けていたため、生の
`sdf_to_mesh` が res 32〜256 すべてで水密 (境界 edge 0 / `χ = 2`) だったのに、
既定 config (res 128) で境界 edge 741 + 非多様体 285 + `χ = −86` になっていた。
測った全 case で「修復が変えたなら必ず悪化」で、改善した case は 0 件。

- 水密な mesh には破壊的操作 (退化除去 / 頂点マージ / 重複面除去) を掛けない
- 掛けた結果が悪化したら採らない (非回帰)
- 頂点マージ許容量を cell 幅相対にした (旧 `5e-3` は res 128 で cell の 16%、
  破れ始める閾値は約 8%)
- 水密性の判定から退化三角形を外した。零面積 sliver を欠陥に数えると、水密な
  mesh でも破壊的修復に入って境界 edge 216 枚を作る
- 向きは符号付き体積で大域的に決める。facet ごとに勾配で判定すると隣接 facet と
  winding が食い違い、幾何的に閉じた mesh に境界 edge が 288 枚現れる

**`SafetyLaw` が doc で宣言した検査を一部持っていなかった**

- `Throw::force` を Overforce の対象に加えた。module doc と `max_force` の doc は
  当初から対象と書いていたが、実装は `Throw` 腕で force を捨てていた
- 速度 / 力 / 角度を大きさで判定するようにした。符号なし比較では `-5000` が
  素通りし、`Rotate` だけが `abs` を取っていて同 file 内で契約が不統一だった
- `NaN` 座標を `OutOfWorkspace` にした。6 つの比較すべてが false になるため
  「範囲内」と判定されていた。違反 0 件が安全ではなく比較が成立していない状態

**`MetricSize::from_f32_snap` が非有限と大きな有限値で誤った値を返していた**

- 範囲外は距離計算に任せず明示的に clamp する。距離で argmin を取ると入力が
  大きいほど候補間の差 (最大 6mm) が仮数に吸収され、`1e9` 以上で最遠の M2 が
  返っていた (doc は「上限 clamp」と記載)。f64 に上げても `f32::MAX` では
  相対 1.8e-38 で潰れるので、精度を上げる方向では直らない
- 非有限を弾く `MetricSize::try_from_f32` を追加し、`runtime_parser` の 11 箇所を
  そちらに通した。LLM が生成した値が非有限でも M4 のねじ穴が出ていた経路を閉じた
- `COUNTERSUNK_TAPER_ANGLE_DEG` を `countersink` が実際に読むようにした。
  pub 宣言されているだけで一度も参照されておらず、定数を変えても形状が
  変わらなかった (90° では `tan(45°) = 1` なので値は従来と厳密に一致)

#### 包囲が矛盾した箱の扱いを 3 つの呼び出し元すべてで契約どおりにした (2026-10-01)

`probe_ball` / `probe_pair` / `gap_exceeds` の doc はいずれも「包囲が矛盾した箱では
主張しない」と書いていたが、実装は **区間だけで決まった箱では矛盾を見ていなかった**。
矛盾は 2 つの包囲のどちらかが健全でないことなので、区間側の主張も信用できない。
実測で `alice_sdf` の `eval_interval` が真の最小値を包囲から外す case (`rounded_cone`)
があり、それは偽の `proven` を生む向きの誤りなので、刈らずに未決定へ倒す。

- `gap_exceeds`: `iv.lo > 0.0` の早期 return を外し、`refine` を単一の判断点にした
- `probe_ball`: `interval_sign` が先に決まった箱でも `refine` を通す。締めた区間を
  優先しつつ区間側へ戻せる形にして、`Interval::new` の外側丸めで `iv.lo` が厳密に 0 の
  箱の符号が `None` に倒れる退行を避けた
- `probe_pair`: 矛盾判定を `decided_ok` の手前へ移した。`witness` の評価位置は変えて
  いないので、報告される残差は従来と同じ

決着力の退行は無い (`tests/law_corpus_oracle.rs` 9 本が green、真の核 5 件 × probe
3 半径はすべて `Proven` のまま)。この不整合は mutants の生存変異
`replace > with == in gap_exceeds` が指していた。

#### Lipschitz 包囲の算術を mutants の測定集合内で固定した (2026-10-01)

第 2 の証明経路を入れた commit は、その経路を叩く test を `tests/law_corpus_oracle.rs`
にしか持っていなかった。mutants は `--lib --test analytic_law --test law_tests` で
回すので、この file は測定集合の外にある。結果として CI の test job と local の
preflight は両方 green なのに、`Quality Deep` の mutants gate だけが生存変異 19 件で
落ちた (4 shard のうち 1/4 と 3/4)。

`law.rs` の `core_probe_tests` (= `--lib` に載る) に閉形式 test 5 本を足して、
`lipschitz_enclosure` の算術 6 箇所と `refine_with_lipschitz` の境界判定を固定した。

- 辺長 `(2, 2, 1)` の箱は半対角が `0.5·√(4+4+1) = 1.5` で f32 厳密になるので、
  `L = 2` / `f(c) = 10` の包囲 `[7, 13]` を厳密な期待値として使える
- 箱の 3 区間はすべて非対称に取る。対称区間だと `hi - lo` を `hi / lo` に変えても
  `-1` になり、二乗で符号が消えて辺長の二乗が変わらないため変異が見えない
- `if lo > hi` は 1 点交差と空交差の 2 本で挟む。`>=` は決着できる cell を未決定に
  落とし、`==` は空交差を矛盾として扱わず `lo > hi` の壊れた区間を下流に流すので、
  向きが逆の 2 つの誤りになる
- 境界を測る test の区間は `Interval::new` の外側丸めを避けて struct literal で組む

#### `laser_pattern::gcd_f64` が最後の商を落としていた (2026-09-30)

Euclid 互除法の更新順が誤っており、剰余が eps 未満になって `break` する時点で
除数の繰り上げを通らないため、1 手前の値を返していた。測った 8 ケースすべてで
誤りで、`gcd(10,5)` が 10、`gcd(10,7)` が 3、`gcd(100,35)` が 30 になる。

影響は `guilloche` (ハイポトロコイド) の描画範囲。周期 `2π·r/gcd(R,r)` が短く
出るため曲線が全体の 16.7〜50% しか描かれず、始点に戻らないまま途中で切れて
いた。既存 test は返る点数しか見ていなかったので green のままだった。

#### `ThermalField` の bracket が両方向とも間違った側に寄っていた (2026-09-29)

温度の bracket は対流熱伝達率 `h` を両端 (`h = 0` / `h = ∞`) で挟んでいたが、
**形状について同じことを考えていなかった**。区間演算で内外が決まらないセルが
あるので真の材料 `M` は `Inside ⊆ M ⊆ Inside ∪ Undecided` の範囲にあり、
両方の run に `Inside ∪ Undecided` (真より材料が多い側) を使っていた。

材料を増やした時に最高温度が動く向きは **境界条件によって逆**:

| 境界条件 | 材料を増やすと | 理由 |
|---|---|---|
| 断熱 (`h = 0`) | **下がる** | 質量が増えて同じ熱量を吸う |
| 等温 (`h = ∞`) | **上がる** | 周囲温度に固定される面が熱源から遠のく |

したがって旧実装では **上界は真より低く、下界は真より高い** — bracket が
両側から食われ、未定に落ちるべきものが **偽の合格 / 偽の違反**になっていた。
誤差は未確定セルの体積比に比例するので、薄い形状ほど大きい。

不等式を順に適用すると両端とも最小材料で極値を取る:

```
T(M, h_true) ≤ T_断熱(M) ≤ T_断熱(Inside)      (h / 材料 とも単調減少)
T(M, h_true) ≥ T_等温(M) ≥ T_等温(Inside)      (h は単調減少、材料は単調増加)
```

- **両方の run を `Inside` だけで解く**。`Inside ∪ Undecided` の run は不要
  (4 通り解いても min/max はこの 2 つに来る)。実装は単純になり、かつ
  `max` / `min` が `(M, h)` 全域で `M = Inside` に来るので **緩くもならない**。
- `Inside` に絞ると顕在化する経路を塞いだ:
  - 内部と確定したセルが無い → `ThermalGridUnusable`
  - **熱源が材料に乗らない** → 同上。0.4.0 は「形状の外の熱源は効かない」と
    黙って捨てており、熱が入らず上界も周囲温度になる **偽の合格**の経路だった
    (`Inside ∪ Undecided` で解いていたので踏みにくかっただけで、修正で新しく
    作った穴ではなく元からあった穴が見えるようになったもの)
  - **熱源のある材料が格子の都合で分断されている** → 同上。本当に分かれている
    部品と区別するため、`Inside` の連結成分と `Inside ∪ Undecided` の連結成分を
    比べる (後者で繋がっているのに前者で切れていれば格子の都合、閾値不要)
- `Evidence` の model 文字列を「境界条件 h と形状を両端で挟む: 上界 = 断熱 ×
  内部確定セルのみ、下界 = 等温 × 同」に更新。

#### 追加した oracle (`law::evidence_gate_tests`)

設計が材料に対する単調性 2 本に全面的に依存するので、**実装より先に**その
2 本を書いて実測した (落ちたら設計の前提が崩れるため)。

- `material_moves_the_peak_in_opposite_directions_per_boundary` — 断熱で
  材料を増やすと下がり、等温で上がること
- `bracket_contains_every_admissible_material_set` — `Undecided` セルを
  0 / 25 / 50 / 75 / 100 % 採用した材料集合をすべて解き、**法則が報告した**
  `[lo_c, hi_c]` の内側に入ること。形状 (半径) を変えるのではなく
  `Undecided` の部分集合を直接作るのが要点で、範囲を外れた形状を混ぜると
  「入らなくて当然」になり oracle が嘘の red を出す。また bracket は
  solver を直接呼ばず法則の報告値から読む (直接呼ぶと法則がどの形状を
  選んでいるかを見ないので、形状選択を戻しても落ちない test になる)
- `a_source_outside_the_material_is_not_silently_passed` (`tests/analytic_thermal.rs`)

破壊試験: `check_thermal_field` の形状を `Inside ∪ Undecided` に戻すと
`bracket_contains_every_admissible_material_set` **だけ**が落ちる (他 6 本は
green のまま = 落ちるべきものだけが落ちる)。落ち方は「bracket の中点なのに
合格になった」で、偽の合格そのものが再現する。

#### `lol.gbnf` が publish された crate に入らず、公開版が build 不能だった (2026-09-28)

`pub const LOL_GBNF` は `include_str!("../../lol.gbnf")` で **package の外**
(workspace root) を指していた。`include_str!` は compile 時に解決されるが、
`cargo package` は package directory の外の file を `.crate` に含めないので、
**crates.io から取得した crate は該当 file を持たず compile に失敗する**。

公開した 0.3.0 では `include_str!` が `llm-bridge` feature の `bridge` module の中にあり、影響は
その feature を有効にした利用者 (既定の feature では compile できる) その後 `LOL_GBNF` を feature gate の無い
`pub const` にしたので、移動しなければ 0.4.0 では全利用者に及んでいた 実証: CI の `cargo-semver-checks` が
baseline の**公開済 0.3.0** の rustdoc build に失敗していた

```
error: couldn't read `.../alice-lol-0.3.0/src/bridge/../../../lol.gbnf`:
       No such file or directory
```

- canonical を `alice-lol/lol.gbnf` に移動 (workspace root から package 内へ)。
  `include_str!` は `"../lol.gbnf"` になり、参照先が package に収まる
- 参照は 2 箇所のみ (`alice-lol/src/lib.rs` / `alice-lol/tests/lol_gbnf_test.rs`)。
  下流 (非公開の pipeline crate → text-to-print) は `alice_lol::LOL_GBNF` の re-export 経由
  なので影響なし。grammar の単一 source 運用 (copy 廃止、2026-09-14) は維持
- symlink は張っていない。Windows の CI job で git symlink の checkout が
  問題になり得るため、単純な移動で解決している

**注意:** この修正後も CI の `cargo-semver-checks` (informational) は失敗し続ける。
baseline に使われる **publish 済 0.3.0 が壊れたまま**だからで、0.4.0 が
publish されるまで解消しない。追いかけないこと。

- **alice-sdf 1.10.2 の `impl Drop for SdfNode` に test code を追従** (`7292552` / `2753894`) — `match node { SdfNode::Union { a, b } => .. }` / `let SdfNode::Polygon2D { .. } = expr else` の値 destructure 10 箇所が E0509 (Drop 型から field を move 不可) になっていたのを `match &node` + `&**a` に変更 (production code 変更なし)
- **fuzz.yml が `alice-stubs` の空 alice-sdf stub で lib を build しており 3 target とも導入以来 compile 不能だった** (`c6610e2`) — job-level `continue-on-error` で silent green になっていた ci.yml と同じ実 sibling checkout (ALICE-SDF / LLM / Kinematics) + inline stub に揃え、build step を blocking / run step のみ informational に分離
- **CI `Security & Hygiene` red (`536f339`)**: `alice-stubs` action の alice-llm stub が `features = default, grammar` しか宣言しておらず、`llm-bridge` が要求する `simd` / `parallel` で cargo-deny / semver-checks の resolve が失敗 stub の feature 宣言を実 crate に追従 (stub は実 crate の feature list を鏡写しにする、が原則)
- **`llm-bridge` feature の alice-llm 依存に `simd` + `parallel` を追加** 従来 `features = ["grammar"]` のみで forward が single-thread / SIMD なしになっており、bridge 経由 (text-to-print sidecar 等) は alice-llm 直接 example より数倍遅かった MiniCPM5-2B で 1 prompt (system prompt ~600 token) 58 → 24.5 s 残りは alice-llm の逐次 prefill (batch prefill 未実装、ALICE-LLM 側 issue)

## [0.3.0] - 2026-09-13

### Added

- **`IntentNode::Music { packet: [u8; 8] }`** — L1 Musical Intent variant carrying an opaque 8-byte payload. Interpretation is defined by `alice_synth::intent::MusicIntent` (byte 0: genre / 1: mood / 2: length_bars / 3: tempo_bpm_offset / 4: key / 5: mode / 6-7: variation_seed LE). Consumers deserialize via `MusicIntent::from_bytes(packet)` and render via `synthesize()` or a `PlanHead` implementation.
- `music_intent(packet: [u8; 8]) -> IntentNode` — const constructor matching the style of other verb constructors (grasp / walk / etc.).
- 5 unit tests exercising construction, roundtrip, composition in `Sequence` and `Parallel`, and equality.

### Changed

- `alice-sdf` dep bumped `1.7.4` → `1.9.0` (crates.io publish landed with NPR / SIMD batch / GPU bytecode Phase 12-D/13/14).
- `physics` feature: removed the `alice-sdf/physics` feature reference. alice-sdf 1.9.0 dropped its physics / codec / asp / font / cache bridge features for the crates.io publish; the corresponding cfg-gated bridge modules stay retained on the alice-sdf side for restoration in a later release. `dep:alice-physics` is kept so the feature remains structurally intact for path-dep users on the sibling repo workflow.

### Notes

- Cross-crate contract with `alice-synth`: the 8-byte packet is the only interface (no crate dep in either direction). See `alice-synth` commit `c41de9b`'s companion `IntentNode::Music` landing.

## [0.2.0] - 2026-07-23

### Removed (temporary, restoration scheduled alongside alice-sdf 1.8.0)

- **`physics` feature** — previously enabled `alice-sdf/physics` and
  re-exported `sdf_to_physics_field` / `CompiledSdfField` /
  `attach_physics` / `simulate_sdf` / `SimulatedSdf`. Removed because
  `alice-sdf` 1.7.4 dropped its `physics` bridge for the crates.io
  publish (transitive dep chain not yet on crates.io). The
  corresponding `pub use alice_sdf::physics_bridge::*;` lines in
  `lib.rs` are `#[cfg(feature = "physics")]`-gated so they simply
  don't activate on crates.io 0.2.0. `path` users on the sibling repo
  workflow are unaffected. Restore alongside alice-sdf 1.8.0.

### Fixed

- Keyword `signed-distance-function` (24 chars) → `distance-field`
  (14 chars) to satisfy the crates.io 20-char limit.

### Added

- **LLM Guided Generation bridge (Phase X.8, B-5 → B-9-A)** behind the
  new `llm-bridge` feature. Off by default so pure-geometry users
  don't pay for the `alice-llm` dependency.
  - `lol.gbnf` at the workspace root: hand-written GBNF grammar
    covering the 124 constructs `runtime_parser::parse_lol` accepts.
    Bucketed by argument shape (`prim_1f` / `prim_2f` / ... /
    `op_variadic` / `op_k_children` / `mod_1f_child` / ...) rather
    than one rule per construct, so ~250 lines cover the full DSL.
  - `alice_lol::bridge` module (feature-gated):
    - `lol_grammar() -> &'static Grammar` — `OnceLock`-cached parse
      of the bundled `lol.gbnf` (compiled in via `include_str!`, no
      filesystem I/O at runtime).
    - `LOL_FSM_MAX_DEPTH: usize = 4096` — recommended
      `Fsm::with_max_depth` for the LOL grammar; the default 256 is
      too tight for deeply nested `translate + smooth_union` chains.
    - `BridgeError { GrammarGen(GrammarGenError), Parse(ParseError) }`
      with `Display`, `std::error::Error`, and both `From` impls.
    - `generate_sdf_from_prompt(&mut Llama3Model<'_>, &GgufTokenizer,
      prompt: &str, max_new_tokens: usize) -> Result<SdfNode,
      BridgeError>` — one-call wrapper: runs
      `Llama3Model::generate_grammar` with `temperature = 1.0` and
      `top_k = 1` (deterministic greedy), trims the generated text,
      and hands it to `runtime_parser::parse_lol`.
    - Re-exports from `alice-llm`: `Grammar / Fsm / FsmError /
      CharSet / parse_gbnf / GrammarTokenizer /
      mask_logits_by_grammar / advance_fsm_on_emit / Llama3Model /
      GgufTokenizer / GenerateResult / GrammarGenError`. Downstream
      writes `use alice_lol::bridge::*` and avoids a direct
      `alice-llm` dep.
  - `examples/prompt_to_sword.rs` — end-to-end demo (GGUF + prompt →
    `SdfNode` + optional STL via `print_export::node_to_stl`).
    `cargo run --example prompt_to_sword --features llm-bridge --
    --model <path> --prompt "..." --stl out.stl`.
- **CI**: matrix now covers both feature configurations — macos with
  default features (backward-compat baseline) and ubuntu with
  `--features llm-bridge` (grammar features gated by CI). `cargo
  build --examples` runs on both rows; `required-features` on the
  demo auto-skips it on the macos default row. `ALICE-LLM` is checked
  out as a sibling directory so the optional path dep resolves.
- **13 golden parse tests** (`tests/lol_gbnf_test.rs`) validate the
  grammar file itself, the shipped `examples/sword.lol` snippet, and
  reject known-bad syntax (typos, unbalanced parens,
  variadic-with-single-child, empty input, `{expr}` syntax reserved
  for the proc_macro path).

### Notes

- Real-model smoke run against Qwen 3.5-4B Q4_K_M (Metal, CPU
  hybrid, ~1 tok/s) validated the API end-to-end: prompt `"generate
  lol: sphere(1.5)"` produced `SdfNode::Sphere { radius: 1.5 }` in
  ~477 s.
  A shorter prompt without a primed example triggered
  `BridgeError::Parse` (grammar mask allowed the model to reach
  `with_material` before `max_new_tokens` capped it mid-parse) —
  exactly the two-stage safety net (`FSM mask` + `runtime_parser`)
  the design intended.
- Fine-tuned LOL emission is future work. The grammar mask
  guarantees the output is syntactically valid LOL; semantic quality
  (does the SDF match the prompt?) tracks the underlying model.
- Vulkan smoke run (Phase X.8 B-9-B) and a version bump to
  0.2.0 (additive `llm-bridge` feature is SemVer-minor) are
  follow-up work.

## [0.1.0]

Initial ALICE-LOL release. `proc_macro` DSL compiling to `SdfNode` +
GLSL / WGSL / HLSL transpilation. See `SPEC.md` for the full v0.5
DSL surface: 124 constructs across primitives, operations,
transforms, modifiers, 3D-print structural intent, time, and law.
Ships with:

- `alice-lol-macro` — proc_macro parser + `SdfNode` codegen.
- `alice-lol` — re-exports, `runtime_parser::parse_lol`,
  `print_export` (STL / 3MF / OBJ / FBX), `law` (NonOverlap /
  Containment / MinThickness with `LawSet` + `detect_contradictions`
  + residual reports), `laser_pattern` generator (hatch / halftone /
  guilloche / turing etc.), `pruned_compile` (interval-based space
  culling), `roblox_export` (behind the `roblox` feature).

[Unreleased]: https://github.com/ext-sakamoro/ALICE-LOL/compare/alice-lol-v0.4.2...HEAD
[0.4.2]: https://github.com/ext-sakamoro/ALICE-LOL/compare/alice-lol-v0.4.1...alice-lol-v0.4.2
[0.4.1]: https://github.com/ext-sakamoro/ALICE-LOL/compare/alice-lol-v0.4.0...alice-lol-v0.4.1
[0.4.0]: https://github.com/ext-sakamoro/ALICE-LOL/compare/alice-lol-v0.3.0...alice-lol-v0.4.0
[0.3.0]: https://github.com/ext-sakamoro/ALICE-LOL/releases/tag/alice-lol-v0.3.0
