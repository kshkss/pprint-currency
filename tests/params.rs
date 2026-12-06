//! 書式の値の検証と、自分で値を決めた書式（速い経路に当てはまらない組み合わせを含む）の網羅
mod common;

use pprint_currency::{
    CurrencyFormat, CurrencyParams, CurrencyPattern, FormatError, Grouping, NumberFormat,
    NumberParams, NumberPattern, PatternError,
};

#[test]
fn custom_params_match_reference() {
    let vals = common::values();
    let mut n = 0;
    let groupings: [Grouping; 10] = [
        3.into(),
        2.into(),
        4.into(),
        1.into(),
        (3, 3).into(),
        (3, 2).into(),
        (2, 2).into(),
        (2, 3).into(),
        (3, 4).into(),
        (4, 3).into(),
    ];
    for g in groupings {
        let (pr, sc) = (g.primary(), g.secondary());
        // 最小桁数 25 は、0 で埋めた数字が u64 の最大桁数（20）を超える場合
        for (mg, mi) in [1u8, 2, 3, 4]
            .into_iter()
            .flat_map(|mg| [(mg, 1u8), (mg, 4), (mg, 25)])
        {
            for d in [0u8, 1, 2, 3, 4, 5, 8, 9, 10, 15, 19] {
                for (group, decimal) in [(",", "."), ("\u{202f}", ","), ("", "")] {
                    let cp = CurrencyParams {
                        decimal: decimal.into(),
                        group: group.into(),
                        grouping: g,
                        min_grouping: mg,
                        min_int_digits: mi,
                        frac_digits: d,
                        positive_prefix: "+[".into(),
                        positive_suffix: "]".into(),
                        negative_prefix: "−(".into(),
                        negative_suffix: ") 円".into(),
                    };
                    // 数値は負の値の前に負符号を付けるだけ
                    let np = CurrencyParams {
                        positive_prefix: "".into(),
                        positive_suffix: "".into(),
                        negative_suffix: "".into(),
                        ..cp.clone()
                    };
                    let f = NumberFormat::new(NumberParams {
                        decimal: decimal.into(),
                        group: group.into(),
                        grouping: g,
                        min_grouping: mg,
                        min_int_digits: mi,
                        frac_digits: d,
                        minus_sign: cp.negative_prefix.clone(),
                    })
                    .unwrap();
                    let c = CurrencyFormat::new(cp.clone()).unwrap();
                    for &v in &vals {
                        let want_n = common::reference(&np, v);
                        let want_c = common::reference(&cp, v);
                        let mut s = String::from("前");
                        f.write_i64(&mut s, v);
                        assert_eq!(
                            &s["前".len()..],
                            want_n,
                            "{pr},{sc} mg={mg} mi={mi} d={d} {v}"
                        );
                        assert_eq!(
                            c.format_i64(v),
                            want_c,
                            "currency {pr},{sc} mg={mg} mi={mi} d={d} {v}"
                        );
                        if let Ok(v32) = i32::try_from(v) {
                            assert_eq!(
                                f.format_i32(v32),
                                want_n,
                                "i32 {pr},{sc} mg={mg} mi={mi} d={d} {v}"
                            );
                            assert_eq!(
                                c.format_i32(v32),
                                want_c,
                                "currency i32 {pr},{sc} mg={mg} mi={mi} d={d} {v}"
                            );
                        }
                        n += 1;
                    }
                }
            }
        }
    }
    println!("{n} 件一致");
}

/// 4 つの関数（`NumberFormat` / `CurrencyFormat` の `new` と `from_pattern`）に同じ値を渡すための書式
#[derive(Clone)]
struct Spec {
    grouping: Grouping,
    min_grouping: u8,
    min_int_digits: u8,
    frac_digits: u8,
    /// `grouping` と `min_int_digits` を表す書式文字列の数値部。書式文字列で表せない値なら None
    pattern: Option<String>,
}

impl Spec {
    fn base() -> Self {
        Spec {
            grouping: 3.into(),
            min_grouping: 1,
            min_int_digits: 1,
            frac_digits: 2,
            pattern: Some("#,##0".into()),
        }
    }

    fn number_params(&self) -> NumberParams<'static> {
        NumberParams {
            decimal: ".".into(),
            group: ",".into(),
            grouping: self.grouping,
            min_grouping: self.min_grouping,
            min_int_digits: self.min_int_digits,
            frac_digits: self.frac_digits,
            minus_sign: "-".into(),
        }
    }

    fn currency_params(&self) -> CurrencyParams<'static> {
        CurrencyParams {
            decimal: ".".into(),
            group: ",".into(),
            grouping: self.grouping,
            min_grouping: self.min_grouping,
            min_int_digits: self.min_int_digits,
            frac_digits: self.frac_digits,
            positive_prefix: "$".into(),
            positive_suffix: "".into(),
            negative_prefix: "-$".into(),
            negative_suffix: "".into(),
        }
    }

    fn number_pattern<'a>(&self, pattern: &'a str) -> NumberPattern<'a> {
        NumberPattern {
            pattern,
            decimal: ".".into(),
            group: ",".into(),
            minus_sign: "-".into(),
            min_grouping: self.min_grouping,
            frac_digits: self.frac_digits,
        }
    }

    /// `pattern` は記号を含めた通貨の書式文字列
    fn currency_pattern<'a>(&self, pattern: &'a str) -> CurrencyPattern<'a> {
        CurrencyPattern {
            pattern,
            currency_symbol: "$".into(),
            decimal: ".".into(),
            group: ",".into(),
            minus_sign: "-".into(),
            min_grouping: self.min_grouping,
            frac_digits: self.frac_digits,
        }
    }
}

/// 範囲の外の値は、4 つの関数すべてで対応するエラーになる（`from_pattern` は `PatternError::Format`）
#[test]
fn rejects_invalid_params() {
    let width = |n: usize| format!("#,{}0", "#".repeat(n - 1));
    let cases = [
        (
            Spec {
                frac_digits: 20,
                ..Spec::base()
            },
            FormatError::FracDigitsTooLarge,
        ),
        (
            Spec {
                min_grouping: 0,
                ..Spec::base()
            },
            FormatError::MinGroupingZero,
        ),
        // 書式文字列には 0 が 1 つ以上要るので、最小桁数 0 は書式文字列で表せない
        (
            Spec {
                min_int_digits: 0,
                pattern: None,
                ..Spec::base()
            },
            FormatError::MinIntDigitsZero,
        ),
        (
            Spec {
                grouping: 0.into(),
                pattern: Some("#0".into()),
                ..Spec::base()
            },
            FormatError::GroupingZero,
        ),
        (
            Spec {
                grouping: (3, 0).into(),
                pattern: None,
                ..Spec::base()
            },
            FormatError::GroupingZero,
        ),
        (
            Spec {
                grouping: (0, 3).into(),
                pattern: None,
                ..Spec::base()
            },
            FormatError::GroupingZero,
        ),
        (
            Spec {
                grouping: 20.into(),
                pattern: Some(width(20)),
                ..Spec::base()
            },
            FormatError::GroupingTooLarge,
        ),
        (
            Spec {
                grouping: (3, 20).into(),
                pattern: Some(format!("#,{},##0", "#".repeat(20))),
                ..Spec::base()
            },
            FormatError::GroupingTooLarge,
        ),
        (
            Spec {
                grouping: (20, 3).into(),
                pattern: Some(format!("#,###,{}0", "#".repeat(19))),
                ..Spec::base()
            },
            FormatError::GroupingTooLarge,
        ),
    ];
    for (spec, want) in cases {
        let ctx = format!("{:?} {:?}", spec.grouping, spec.pattern);
        assert_eq!(
            NumberFormat::new(spec.number_params()).unwrap_err(),
            want,
            "{ctx}"
        );
        assert_eq!(
            CurrencyFormat::new(spec.currency_params()).unwrap_err(),
            want,
            "{ctx}"
        );
        if let Some(pattern) = &spec.pattern {
            assert_eq!(
                NumberFormat::from_pattern(spec.number_pattern(pattern)).unwrap_err(),
                PatternError::Format(want),
                "{ctx}"
            );
            let pattern = format!("¤{pattern}");
            assert_eq!(
                CurrencyFormat::from_pattern(spec.currency_pattern(&pattern)).unwrap_err(),
                PatternError::Format(want),
                "{ctx}"
            );
        }
    }
}

/// 受け付ける側の境界の値は、4 つの関数すべてで書式を作れて、参照実装と同じ出力になる
#[test]
fn accepts_boundary_params() {
    let cases = [
        Spec {
            frac_digits: 19,
            ..Spec::base()
        },
        Spec {
            grouping: 19.into(),
            pattern: Some(format!("#,{}0", "#".repeat(18))),
            ..Spec::base()
        },
        Spec {
            grouping: (19, 1).into(),
            pattern: Some(format!("#,#,{}0", "#".repeat(18))),
            ..Spec::base()
        },
        Spec {
            grouping: (1, 19).into(),
            pattern: Some(format!("#,{},0", "#".repeat(19))),
            ..Spec::base()
        },
        Spec {
            min_grouping: 255,
            ..Spec::base()
        },
        // 0 が 255 個（3 個ずつ区切る）
        Spec {
            min_int_digits: 255,
            pattern: Some(vec!["000"; 85].join(",")),
            ..Spec::base()
        },
    ];
    let vals = common::values();
    for spec in cases {
        let ctx = format!(
            "{:?} mg={} mi={} d={}",
            spec.grouping, spec.min_grouping, spec.min_int_digits, spec.frac_digits
        );
        let cp = spec.currency_params();
        let np = CurrencyParams {
            positive_prefix: "".into(),
            negative_prefix: "-".into(),
            ..cp.clone()
        };
        let num = NumberFormat::new(spec.number_params()).unwrap();
        let cur = CurrencyFormat::new(cp.clone()).unwrap();
        let pattern = spec.pattern.as_ref().unwrap();
        let num_p = NumberFormat::from_pattern(spec.number_pattern(pattern)).unwrap();
        let pattern = format!("¤{pattern}");
        let cur_p = CurrencyFormat::from_pattern(spec.currency_pattern(&pattern)).unwrap();
        for &v in &vals {
            let (want_n, want_c) = (common::reference(&np, v), common::reference(&cp, v));
            assert_eq!(num.format_i64(v), want_n, "number new {ctx} {v}");
            assert_eq!(num_p.format_i64(v), want_n, "number from_pattern {ctx} {v}");
            assert_eq!(cur.format_i64(v), want_c, "currency new {ctx} {v}");
            assert_eq!(
                cur_p.format_i64(v),
                want_c,
                "currency from_pattern {ctx} {v}"
            );
        }
    }
}

/// 同じ String に続けて書くと全部がつながり、容量いっぱいの String にも追記できる
/// （速い経路・遅い経路、i32・i64 の両方）
#[test]
fn write_appends_repeatedly_and_reallocates() {
    // (グループ幅, 小数桁数): 3 桁区切り・インド式は（features が有効なら）速い経路、(4, 4) と小数 11 桁は遅い経路
    let cases: [(Grouping, u8); 4] = [
        (3.into(), 2),
        ((3, 2).into(), 0),
        (4.into(), 2),
        (3.into(), 11),
    ];
    let vals: [i64; 8] = [
        0,
        5,
        -5,
        1234567,
        -1234567,
        i32::MAX as i64,
        i32::MIN as i64,
        i64::MIN,
    ];
    for (g, d) in cases {
        let num = NumberFormat::new(NumberParams {
            decimal: ".".into(),
            group: "\u{202f}".into(),
            grouping: g,
            min_grouping: 1,
            min_int_digits: 1,
            frac_digits: d,
            minus_sign: "−".into(),
        })
        .unwrap();
        let cur = CurrencyFormat::new(CurrencyParams {
            decimal: ",".into(),
            group: ".".into(),
            grouping: g,
            min_grouping: 1,
            min_int_digits: 1,
            frac_digits: d,
            positive_prefix: "￥".into(),
            positive_suffix: " 円".into(),
            negative_prefix: "−￥".into(),
            negative_suffix: " 円".into(),
        })
        .unwrap();

        // 書き方ごとに: (String に追記する関数, 期待する文字列)
        type Writer<'f> = Box<dyn Fn(&mut String, i64) -> Option<String> + 'f>;
        let writers: [(&str, Writer); 4] = [
            (
                "number i64",
                Box::new(|s, v| {
                    num.write_i64(s, v);
                    Some(num.format_i64(v))
                }),
            ),
            (
                "number i32",
                Box::new(|s, v| {
                    let v = i32::try_from(v).ok()?;
                    num.write_i32(s, v);
                    Some(num.format_i32(v))
                }),
            ),
            (
                "currency i64",
                Box::new(|s, v| {
                    cur.write_i64(s, v);
                    Some(cur.format_i64(v))
                }),
            ),
            (
                "currency i32",
                Box::new(|s, v| {
                    let v = i32::try_from(v).ok()?;
                    cur.write_i32(s, v);
                    Some(cur.format_i32(v))
                }),
            ),
        ];

        for (name, write) in &writers {
            let ctx = format!("{name} {g:?} d={d}");
            // 同じ String に続けて書くと、全部がつながる
            let mut s = String::from("前");
            let mut want = String::from("前");
            for &v in &vals {
                if let Some(w) = write(&mut s, v) {
                    want.push_str(&w);
                    want.push('|');
                    s.push('|');
                }
            }
            assert_eq!(s, want, "{ctx} 連続");
            // 容量いっぱいの String（書くときに再確保が起きる）
            for &v in &vals {
                let mut s = String::with_capacity(16);
                while s.len() < s.capacity() {
                    s.push('x');
                }
                let head = s.clone();
                if let Some(want) = write(&mut s, v) {
                    assert_eq!(s, format!("{head}{want}"), "{ctx} 容量いっぱい {v}");
                }
            }
        }
    }
}

/// const の中で書式の値（`Cow::Borrowed` と `Grouping::new`）を定義でき、そのまま使えること
#[test]
fn const_params() {
    use std::borrow::Cow;
    const EN_IN_NUMBER: NumberParams<'static> = NumberParams {
        decimal: Cow::Borrowed("."),
        group: Cow::Borrowed(","),
        grouping: Grouping::new(3, 2),
        min_grouping: 1,
        min_int_digits: 1,
        minus_sign: Cow::Borrowed("-"),
        frac_digits: 0,
    };
    const DE_EUR: CurrencyParams<'static> = CurrencyParams {
        decimal: Cow::Borrowed(","),
        group: Cow::Borrowed("."),
        grouping: Grouping::new(3, 3),
        min_grouping: 1,
        min_int_digits: 1,
        frac_digits: 2,
        positive_prefix: Cow::Borrowed(""),
        positive_suffix: Cow::Borrowed("\u{a0}€"),
        negative_prefix: Cow::Borrowed("-"),
        negative_suffix: Cow::Borrowed("\u{a0}€"),
    };
    let n = NumberFormat::new(NumberParams {
        frac_digits: 2,
        ..EN_IN_NUMBER
    })
    .unwrap();
    assert_eq!(n.format_i64(-123456789), "-12,34,567.89");
    let c = CurrencyFormat::new(DE_EUR).unwrap();
    assert_eq!(c.format_i64(-123456), "-1.234,56\u{a0}€");
}
