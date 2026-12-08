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
    // miri は遅いので、速い経路のグループ幅（3、(3, 2)、2）と遅い経路の 1 つに絞る
    let groupings = if cfg!(miri) {
        &groupings[4..8]
    } else {
        &groupings[..]
    };
    for &g in groupings {
        let (pr, sc) = (g.primary(), g.secondary());
        // miri は遅いので、速い経路の min_grouping（1〜3）と小数桁数（0、2、3、8）と、
        // 遅い経路の小数 19 桁を通る組み合わせに絞る
        let (mgs, ds, seps): (&[u8], &[u8], &[(&str, &str)]) = if cfg!(miri) {
            (&[1, 2, 3], &[0, 2, 3, 8, 19], &[("\u{202f}", ",")])
        } else {
            (
                &[1, 2, 3, 4],
                &[0, 1, 2, 3, 4, 5, 8, 9, 10, 15, 19],
                &[(",", "."), ("\u{202f}", ","), ("", "")],
            )
        };
        // 最小桁数 25 は、0 で埋めた数字が u64 の最大桁数（20）を超える場合
        let mis: &[u8] = if cfg!(miri) { &[1, 25] } else { &[1, 4, 25] };
        for (mg, mi) in mgs
            .iter()
            .flat_map(|&mg| mis.iter().map(move |&mi| (mg, mi)))
        {
            for &d in ds {
                for &(group, decimal) in seps {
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
    use std::error::Error;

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
        // `#` が無く `0` だけの数値部も、`,` が無ければグループ幅を決めない
        (
            Spec {
                grouping: 0.into(),
                pattern: Some("0".into()),
                ..Spec::base()
            },
            FormatError::GroupingZero,
        ),
        // 書式文字列の幅が u8 に収まらない（256 以上）ときも同じエラー。書式の値では表せないので
        // 書式の値は u8 の最大で代える
        (
            Spec {
                grouping: 255.into(),
                pattern: Some(width(256)),
                ..Spec::base()
            },
            FormatError::GroupingTooLarge,
        ),
        (
            Spec {
                grouping: 255.into(),
                pattern: Some(width(300)),
                ..Spec::base()
            },
            FormatError::GroupingTooLarge,
        ),
    ];
    for (spec, want) in cases {
        let ctx = format!("{:?} {:?}", spec.grouping, spec.pattern);
        // Display は英語のメッセージ
        let msg = match want {
            FormatError::FracDigitsTooLarge => "frac_digits must be 19 or less",
            FormatError::MinGroupingZero => "min_grouping must be 1 or more",
            FormatError::MinIntDigitsZero => "min_int_digits must be 1 or more",
            FormatError::GroupingZero => "grouping width must be 1 or more",
            FormatError::GroupingTooLarge => "grouping width must be 19 or less",
            _ => unreachable!("{want:?}"),
        };
        for e in [
            NumberFormat::new(spec.number_params()).unwrap_err(),
            CurrencyFormat::new(spec.currency_params()).unwrap_err(),
        ] {
            assert_eq!(e, want, "{ctx}");
            assert_eq!(e.to_string(), msg, "{ctx}");
            assert!(e.source().is_none(), "{ctx}");
        }
        if let Some(pattern) = &spec.pattern {
            let currency_pattern = format!("¤{pattern}");
            for e in [
                NumberFormat::from_pattern(spec.number_pattern(pattern)).unwrap_err(),
                CurrencyFormat::from_pattern(spec.currency_pattern(&currency_pattern)).unwrap_err(),
            ] {
                // from_pattern は FormatError を包んで返し、メッセージは同じ。source() は中の FormatError
                assert_eq!(e, PatternError::Format(want), "{ctx}");
                assert_eq!(e.to_string(), msg, "{ctx}");
                let source = e.source().unwrap();
                assert_eq!(source.downcast_ref::<FormatError>(), Some(&want), "{ctx}");
            }
        }
    }
}

/// 受け付ける側の境界の値は、4 つの関数すべてで書式を作れる。書式の値から作った書式は参照実装と、
/// 書式文字列から作った書式は書式の値から作った書式と同じ出力になる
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
            assert_eq!(cur.format_i64(v), want_c, "currency new {ctx} {v}");
            assert_eq!(
                num_p.format_i64(v),
                num.format_i64(v),
                "number from_pattern {ctx} {v}"
            );
            assert_eq!(
                cur_p.format_i64(v),
                cur.format_i64(v),
                "currency from_pattern {ctx} {v}"
            );
            if let Ok(v32) = i32::try_from(v) {
                assert_eq!(num.format_i32(v32), want_n, "number new i32 {ctx} {v}");
                assert_eq!(cur.format_i32(v32), want_c, "currency new i32 {ctx} {v}");
                assert_eq!(
                    num_p.format_i32(v32),
                    num.format_i32(v32),
                    "number from_pattern i32 {ctx} {v}"
                );
                assert_eq!(
                    cur_p.format_i32(v32),
                    cur.format_i32(v32),
                    "currency from_pattern i32 {ctx} {v}"
                );
            }
        }
    }
}

/// 書き込み量が最も多くなる組み合わせ（幅 1 の区切り、長い複数バイトの部品、最小桁数 255、小数 19 桁、
/// 長い前後の文字列）でも、参照実装と同じ出力になる。書き出しは構築時に見積もった量だけ先に確保して
/// unsafe に書くので、見積もりが足りなければ debug ビルドの debug_assert! か miri で落ちる
#[test]
fn writes_longest_output() {
    let group = "\u{1F600}".repeat(10);
    let decimal = "<decimal>".repeat(5);
    let vals = common::values();
    // 幅 1 のとき区切りが最も多い
    let grouping = Grouping::from(1);
    for (mi, d) in [(1u8, 0u8), (1, 19), (21, 0), (255, 0), (255, 19)] {
        let ctx = format!("{grouping:?} mi={mi} d={d}");
        let cp = CurrencyParams {
            decimal: decimal.clone().into(),
            group: group.clone().into(),
            grouping,
            min_grouping: 1,
            min_int_digits: mi,
            frac_digits: d,
            positive_prefix: "前".repeat(100).into(),
            positive_suffix: "後".into(),
            negative_prefix: "負".into(),
            negative_suffix: "後".repeat(200).into(),
        };
        let np = CurrencyParams {
            positive_prefix: "".into(),
            positive_suffix: "".into(),
            negative_prefix: "−".repeat(100).into(),
            negative_suffix: "".into(),
            ..cp.clone()
        };
        let num = NumberFormat::new(NumberParams {
            decimal: decimal.clone().into(),
            group: group.clone().into(),
            grouping,
            min_grouping: 1,
            min_int_digits: mi,
            frac_digits: d,
            minus_sign: np.negative_prefix.clone(),
        })
        .unwrap();
        let cur = CurrencyFormat::new(cp.clone()).unwrap();
        for &v in &vals {
            let (want_n, want_c) = (common::reference(&np, v), common::reference(&cp, v));
            assert_eq!(num.format_i64(v), want_n, "number {ctx} {v}");
            assert_eq!(cur.format_i64(v), want_c, "currency {ctx} {v}");
            if let Ok(v32) = i32::try_from(v) {
                assert_eq!(num.format_i32(v32), want_n, "number i32 {ctx} {v}");
                assert_eq!(cur.format_i32(v32), want_c, "currency i32 {ctx} {v}");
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
