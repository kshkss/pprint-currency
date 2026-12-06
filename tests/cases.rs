//! tests/cases.json に人が書いた書式と期待する出力で確かめる。
//!
//! 期待する出力（`expect`）はドキュメントから手で導いたもの。`source` が `"cldr"` のケースは CLDR の
//! 現実的な値を材料にしたもので、`"edge"` は CLDR に無いエッジケース。各書式について、次を確かめる。
//!
//! - `expect` の値が、期待する文字列になる（i32 に収まる値は i32 でも）
//! - 共通の入力の値で、参照実装（`common::reference`）と同じ出力になる
//! - `pattern` があれば、書式文字列から作った書式が、書式の値から作った書式と同じ出力になる
//! - `write_*` が追記する（CLDR のケースは中身のある `String`、エッジケースは容量いっぱいの `String`）
mod common;

use pprint_currency::{
    CurrencyFormat, CurrencyParams, CurrencyPattern, Grouping, NumberFormat, NumberParams,
    NumberPattern,
};
use serde_json::Value;

fn cases(kind: &str) -> Vec<Value> {
    let v: Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    v[kind].as_array().unwrap().clone()
}

/// `v` がオブジェクトで、キーが `required` をすべて含み、`required` と `optional` 以外を含まないこと。
/// 手で書いた JSON の書き間違い（キー名の誤りなど）で、確かめるはずの観点が黙って省かれないようにする
fn keys(v: &Value, required: &[&str], optional: &[&str], ctx: &str) {
    let obj = v
        .as_object()
        .unwrap_or_else(|| panic!("{ctx}: オブジェクトでない: {v}"));
    for k in obj.keys() {
        assert!(
            required.contains(&k.as_str()) || optional.contains(&k.as_str()),
            "{ctx}: 知らないキー {k}"
        );
    }
    for k in required {
        assert!(obj.contains_key(*k), "{ctx}: {k} が無い");
    }
}

const COMMON_PARAMS: [&str; 6] = [
    "decimal",
    "group",
    "grouping",
    "min_grouping",
    "min_int_digits",
    "frac_digits",
];

fn st(v: &Value, k: &str) -> String {
    v[k].as_str()
        .unwrap_or_else(|| panic!("{k} が無い: {v}"))
        .to_owned()
}

fn n8(v: &Value, k: &str) -> u8 {
    u8::try_from(v[k].as_u64().unwrap_or_else(|| panic!("{k} が無い: {v}"))).unwrap()
}

fn grouping(v: &Value) -> Grouping {
    let g = v["grouping"].as_array().unwrap();
    let w = |i: usize| u8::try_from(g[i].as_u64().unwrap()).unwrap();
    (w(0), w(1)).into()
}

fn number_params(p: &Value) -> NumberParams<'static> {
    NumberParams {
        decimal: st(p, "decimal").into(),
        group: st(p, "group").into(),
        grouping: grouping(p),
        min_grouping: n8(p, "min_grouping"),
        min_int_digits: n8(p, "min_int_digits"),
        frac_digits: n8(p, "frac_digits"),
        minus_sign: st(p, "minus_sign").into(),
    }
}

fn currency_params(p: &Value) -> CurrencyParams<'static> {
    CurrencyParams {
        decimal: st(p, "decimal").into(),
        group: st(p, "group").into(),
        grouping: grouping(p),
        min_grouping: n8(p, "min_grouping"),
        min_int_digits: n8(p, "min_int_digits"),
        frac_digits: n8(p, "frac_digits"),
        positive_prefix: st(p, "positive_prefix").into(),
        positive_suffix: st(p, "positive_suffix").into(),
        negative_prefix: st(p, "negative_prefix").into(),
        negative_suffix: st(p, "negative_suffix").into(),
    }
}

/// 数値の書式を、参照実装に渡す通貨の書式の値にする（負の値の前に負符号を付けるだけ）
fn number_as_currency(p: &NumberParams) -> CurrencyParams<'static> {
    CurrencyParams {
        decimal: p.decimal.to_string().into(),
        group: p.group.to_string().into(),
        grouping: p.grouping,
        min_grouping: p.min_grouping,
        min_int_digits: p.min_int_digits,
        frac_digits: p.frac_digits,
        positive_prefix: "".into(),
        positive_suffix: "".into(),
        negative_prefix: p.minus_sign.to_string().into(),
        negative_suffix: "".into(),
    }
}

/// `[値, 期待する文字列]` の並び
fn expectations(case: &Value) -> Vec<(i64, String)> {
    let rows = case["expect"].as_array().unwrap();
    assert!(!rows.is_empty(), "expect が空: {}", case["name"]);
    rows.iter()
        .map(|row| {
            (
                row[0].as_i64().unwrap(),
                row[1].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// i32 と i64 の書き出し方。書式の種類によらずに同じ確かめ方をするため
trait Format {
    fn write_i32(&self, out: &mut String, v: i32);
    fn write_i64(&self, out: &mut String, v: i64);
    fn format_i32(&self, v: i32) -> String;
    fn format_i64(&self, v: i64) -> String;
}

impl Format for NumberFormat<'_> {
    fn write_i32(&self, out: &mut String, v: i32) {
        NumberFormat::write_i32(self, out, v)
    }
    fn write_i64(&self, out: &mut String, v: i64) {
        NumberFormat::write_i64(self, out, v)
    }
    fn format_i32(&self, v: i32) -> String {
        NumberFormat::format_i32(self, v)
    }
    fn format_i64(&self, v: i64) -> String {
        NumberFormat::format_i64(self, v)
    }
}

impl Format for CurrencyFormat<'_> {
    fn write_i32(&self, out: &mut String, v: i32) {
        CurrencyFormat::write_i32(self, out, v)
    }
    fn write_i64(&self, out: &mut String, v: i64) {
        CurrencyFormat::write_i64(self, out, v)
    }
    fn format_i32(&self, v: i32) -> String {
        CurrencyFormat::format_i32(self, v)
    }
    fn format_i64(&self, v: i64) -> String {
        CurrencyFormat::format_i64(self, v)
    }
}

/// 1 つの書式について、すべての観点を確かめる
fn check(
    name: &str,
    case: &Value,
    f: &impl Format,
    reference: &CurrencyParams,
    from_pattern: Option<&dyn Format>,
) {
    for (v, want) in expectations(case) {
        assert_eq!(f.format_i64(v), want, "{name} {v}");
        if let Ok(v32) = i32::try_from(v) {
            assert_eq!(f.format_i32(v32), want, "{name} i32 {v}");
        }
    }

    let vals = common::values();
    for &v in &vals {
        let want = common::reference(reference, v);
        assert_eq!(f.format_i64(v), want, "{name} 参照実装 {v}");
        if let Ok(v32) = i32::try_from(v) {
            assert_eq!(f.format_i32(v32), want, "{name} 参照実装 i32 {v}");
        }
        if let Some(p) = from_pattern {
            assert_eq!(p.format_i64(v), f.format_i64(v), "{name} 書式文字列 {v}");
            if let Ok(v32) = i32::try_from(v) {
                assert_eq!(
                    p.format_i32(v32),
                    f.format_i32(v32),
                    "{name} 書式文字列 i32 {v}"
                );
            }
        }
    }

    let source = st(case, "source");
    for &v in &vals {
        let want = common::reference(reference, v);
        let heads: Vec<String> = match source.as_str() {
            // 中身のある String（ASCII と複数バイトの文字で終わる）
            "cldr" => vec!["abc".into(), "前".into()],
            // 容量いっぱいの String（書くときに再確保が起きる）
            "edge" => {
                let mut s = String::with_capacity(16);
                while s.len() < s.capacity() {
                    s.push('x');
                }
                vec![s]
            }
            _ => panic!("{name}: source は cldr か edge"),
        };
        for head in heads {
            let mut s = head.clone();
            f.write_i64(&mut s, v);
            assert_eq!(s, format!("{head}{want}"), "{name} 追記 {v}");
            if let Ok(v32) = i32::try_from(v) {
                let mut s = head.clone();
                f.write_i32(&mut s, v32);
                assert_eq!(s, format!("{head}{want}"), "{name} 追記 i32 {v}");
            }
        }
    }
}

#[test]
fn number_cases() {
    let cases = cases("number");
    assert!(!cases.is_empty());
    for case in &cases {
        let name = format!("number {}", st(case, "name"));
        keys(
            case,
            &["name", "source", "params", "expect"],
            &["pattern"],
            &name,
        );
        keys(
            &case["params"],
            &[&COMMON_PARAMS[..], &["minus_sign"]].concat(),
            &[],
            &name,
        );
        // 数値の書式文字列は文字列だけ（記号などは params から取る）
        assert!(
            case["pattern"].is_null() || case["pattern"].is_string(),
            "{name}: pattern は文字列"
        );
        let params = number_params(&case["params"]);
        let reference = number_as_currency(&params);
        let f = NumberFormat::new(params.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let from_pattern = case["pattern"].as_str().map(|pattern| {
            NumberFormat::from_pattern(NumberPattern {
                pattern,
                decimal: params.decimal.clone(),
                group: params.group.clone(),
                minus_sign: params.minus_sign.clone(),
                min_grouping: params.min_grouping,
                frac_digits: params.frac_digits,
            })
            .unwrap_or_else(|e| panic!("{name}: {e}"))
        });
        check(
            &name,
            case,
            &f,
            &reference,
            from_pattern.as_ref().map(|p| p as &dyn Format),
        );
    }
}

#[test]
fn currency_cases() {
    let cases = cases("currency");
    assert!(!cases.is_empty());
    for case in &cases {
        let name = format!("currency {}", st(case, "name"));
        keys(
            case,
            &["name", "source", "params", "expect"],
            &["pattern"],
            &name,
        );
        keys(
            &case["params"],
            &[
                &COMMON_PARAMS[..],
                &[
                    "positive_prefix",
                    "positive_suffix",
                    "negative_prefix",
                    "negative_suffix",
                ],
            ]
            .concat(),
            &[],
            &name,
        );
        if !case["pattern"].is_null() {
            keys(
                &case["pattern"],
                &["pattern", "currency_symbol", "minus_sign"],
                &[],
                &name,
            );
        }
        let params = currency_params(&case["params"]);
        let f = CurrencyFormat::new(params.clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let pattern = &case["pattern"];
        let from_pattern = (!pattern.is_null()).then(|| {
            CurrencyFormat::from_pattern(CurrencyPattern {
                pattern: pattern["pattern"].as_str().unwrap(),
                currency_symbol: st(pattern, "currency_symbol").into(),
                decimal: params.decimal.clone(),
                group: params.group.clone(),
                minus_sign: st(pattern, "minus_sign").into(),
                min_grouping: params.min_grouping,
                frac_digits: params.frac_digits,
            })
            .unwrap_or_else(|e| panic!("{name}: {e}"))
        });
        check(
            &name,
            case,
            &f,
            &params,
            from_pattern.as_ref().map(|p| p as &dyn Format),
        );
    }
}
