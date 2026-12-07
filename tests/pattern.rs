//! 書式文字列（CLDR と同じ構文）から作る書式。
//!
//! 書式文字列の解釈は、書式の値（`NumberParams` / `CurrencyParams`）から作った書式と同じ出力になることで確かめる。
//! 書式の値から作った書式の出力は、tests/cases.rs と tests/params.rs で確かめている
mod common;

use pprint_currency::{
    CurrencyFormat, CurrencyParams, CurrencyPattern, Grouping, NumberFormat, NumberParams,
    NumberPattern, PatternError,
};

/// 記号は `$`、区切りは `,`、小数点は `.`、負符号は `-`、小数 2 桁
fn currency_pattern(pattern: &str) -> CurrencyPattern<'_> {
    CurrencyPattern {
        pattern,
        currency_symbol: "$".into(),
        decimal: ".".into(),
        group: ",".into(),
        minus_sign: "-".into(),
        min_grouping: 1,
        frac_digits: 2,
    }
}

/// `currency_pattern` と同じ部品で、前後の文字列を指定した書式の値
fn currency_params(
    grouping: Grouping,
    min_int_digits: u8,
    [pp, ps, np, ns]: [&str; 4],
) -> CurrencyParams<'_> {
    CurrencyParams {
        decimal: ".".into(),
        group: ",".into(),
        grouping,
        min_grouping: 1,
        min_int_digits,
        frac_digits: 2,
        positive_prefix: pp.into(),
        positive_suffix: ps.into(),
        negative_prefix: np.into(),
        negative_suffix: ns.into(),
    }
}

/// 区切りは `,`、小数点は `.`、負符号は `-`、小数 2 桁
fn number_pattern(pattern: &str, min_grouping: u8) -> NumberPattern<'_> {
    NumberPattern {
        pattern,
        decimal: ".".into(),
        group: ",".into(),
        minus_sign: "-".into(),
        min_grouping,
        frac_digits: 2,
    }
}

/// 書式文字列から作った書式が、書式の値から作った書式と、共通の入力の値で同じ出力になる
#[track_caller]
fn assert_currency_same(p: CurrencyPattern, params: CurrencyParams) {
    let pattern = p.pattern.to_owned();
    let from_pattern = CurrencyFormat::from_pattern(p).unwrap();
    let from_params = CurrencyFormat::new(params).unwrap();
    for v in common::values() {
        assert_eq!(
            from_pattern.format_i64(v),
            from_params.format_i64(v),
            "{pattern} {v}"
        );
        if let Ok(v32) = i32::try_from(v) {
            assert_eq!(
                from_pattern.format_i32(v32),
                from_params.format_i32(v32),
                "{pattern} i32 {v}"
            );
        }
    }
}

#[track_caller]
fn assert_number_same(p: NumberPattern, params: NumberParams) {
    let pattern = p.pattern.to_owned();
    let from_pattern = NumberFormat::from_pattern(p).unwrap();
    let from_params = NumberFormat::new(params).unwrap();
    for v in common::values() {
        assert_eq!(
            from_pattern.format_i64(v),
            from_params.format_i64(v),
            "{pattern} {v}"
        );
        if let Ok(v32) = i32::try_from(v) {
            assert_eq!(
                from_pattern.format_i32(v32),
                from_params.format_i32(v32),
                "{pattern} i32 {v}"
            );
        }
    }
}

#[test]
fn currency_sign_run_is_one_symbol() {
    for pat in ["¤¤#,##0.00", "¤¤¤#,##0.00", "¤¤¤¤¤#,##0.00"] {
        assert_currency_same(
            currency_pattern(pat),
            currency_params(3.into(), 1, ["$", "", "-$", ""]),
        );
    }
}

/// `'` で囲んだ文字は書いたとおりに出る。`''` は `'`。負のサブパターンが無ければ、負の値は負符号＋正のパターン
#[test]
fn quoted_literals() {
    let cases = [
        ("'x'#,##0", ["x", "", "-x", ""]),
        ("#,##0''", ["", "'", "-", "'"]),
        ("'a;b'#,##0", ["a;b", "", "-a;b", ""]),
        ("#,##0'%'", ["", "%", "-", "%"]),
        ("'¤'#,##0", ["¤", "", "-¤", ""]),
        ("'o''clock'#,##0", ["o'clock", "", "-o'clock", ""]),
    ];
    for (pat, affixes) in cases {
        assert_currency_same(currency_pattern(pat), currency_params(3.into(), 1, affixes));
    }
}

/// 整数部の `#` と `0` の数がグループ幅になり、`0` の数が最小桁数（`min_int_digits`）になる
#[test]
fn integer_zeros_set_min_int_digits() {
    // (書式文字列, グループ幅, 最小桁数, min_grouping)
    let cases: [(&str, Grouping, u8, u8); 8] = [
        ("#,##0", 3.into(), 1, 1),
        ("0,000", 3.into(), 4, 1),
        ("00,000", 3.into(), 5, 1),
        ("#,000", 3.into(), 3, 1),
        ("00,000,000", 3.into(), 8, 1),
        ("0,00,00,000", (3, 2).into(), 8, 1),
        ("0,000", 3.into(), 4, 2),
        ("00,000", 3.into(), 5, 2),
    ];
    for (pat, grouping, min_int_digits, min_grouping) in cases {
        assert_number_same(
            number_pattern(pat, min_grouping),
            NumberParams {
                decimal: ".".into(),
                group: ",".into(),
                grouping,
                min_grouping,
                min_int_digits,
                frac_digits: 2,
                minus_sign: "-".into(),
            },
        );
    }

    assert_currency_same(
        currency_pattern("¤0,000.00;(¤0,000.00)"),
        currency_params(3.into(), 4, ["$", "", "($", ")"]),
    );
    // 負のパターンの数値部は使わない（最小桁数も正のパターンから取る）
    assert_currency_same(
        currency_pattern("¤#,##0.00;-¤0,000.00"),
        currency_params(3.into(), 1, ["$", "", "-$", ""]),
    );
}

/// 整数部の `0` は 255 個まで。256 個目の `0` で `PatternError::Unexpected` になる
#[test]
fn integer_zeros_at_most_255() {
    // `0` を n 個並べ、右の 3 個をグループにした書式文字列（`"00…0,000"`）
    let zeros = |n: usize| format!("{},000", "0".repeat(n - 3));

    let pat = zeros(255);
    assert_currency_same(
        currency_pattern(&pat),
        currency_params(3.into(), 255, ["", "", "-", ""]),
    );

    let pat = zeros(256);
    // 256 個目の `0` は最後の文字
    let want = PatternError::Unexpected {
        ch: '0',
        pos: pat.len() - 1,
    };
    let e = CurrencyFormat::from_pattern(currency_pattern(&pat)).unwrap_err();
    assert_eq!(e, want);
    assert_eq!(e.to_string(), "unexpected '0' at byte 256 in pattern");
    let e = NumberFormat::from_pattern(number_pattern(&pat, 1)).unwrap_err();
    assert_eq!(e, want);
}

/// 解釈できない書式文字列は、エラーの種類・バイト位置・英語のメッセージがこのとおりになる。
/// 範囲の外の値で `PatternError::Format` になる場合は tests/params.rs の `rejects_invalid_params` で確かめる
#[test]
fn rejects_invalid_patterns() {
    use std::error::Error;

    let unexpected = |ch, pos| PatternError::Unexpected { ch, pos };
    let currency = [
        (
            "#,##0%",
            unexpected('%', 5),
            "unexpected '%' at byte 5 in pattern",
        ),
        (
            "#,##0.00‰",
            unexpected('‰', 8),
            "unexpected '‰' at byte 8 in pattern",
        ),
        (
            "*x#,##0",
            unexpected('*', 0),
            "unexpected '*' at byte 0 in pattern",
        ),
        (
            "+#,##0",
            unexpected('+', 0),
            "unexpected '+' at byte 0 in pattern",
        ),
        (
            "@@#",
            unexpected('@', 0),
            "unexpected '@' at byte 0 in pattern",
        ),
        (
            "#,##0E0",
            unexpected('E', 5),
            "unexpected 'E' at byte 5 in pattern",
        ),
        (
            "#,##0.0,0",
            unexpected(',', 7),
            "unexpected ',' at byte 7 in pattern",
        ),
        (
            "#,##5",
            unexpected('5', 4),
            "unexpected '5' at byte 4 in pattern",
        ),
        (
            "#,##0.0.0",
            unexpected('.', 7),
            "unexpected '.' at byte 7 in pattern",
        ),
        (
            "¤#,##0;-¤#,##0;x",
            unexpected(';', 16),
            "unexpected ';' at byte 16 in pattern",
        ),
        // `,` は両側に `#` か `0` があるときだけ書ける。連続・末尾・先頭の `,` はその位置で拒否する
        (
            "#,,##0",
            unexpected(',', 2),
            "unexpected ',' at byte 2 in pattern",
        ),
        (
            "#,##0,",
            unexpected(',', 5),
            "unexpected ',' at byte 5 in pattern",
        ),
        (
            "#,##0,.00",
            unexpected(',', 5),
            "unexpected ',' at byte 5 in pattern",
        ),
        (
            "¤,##0",
            unexpected(',', 2),
            "unexpected ',' at byte 2 in pattern",
        ),
        // グループ幅に使わない左側のグループも空にはできない
        (
            "#,,##,##0",
            unexpected(',', 2),
            "unexpected ',' at byte 2 in pattern",
        ),
        // 負の書式の数値部も同じ
        (
            "¤#,##0;¤#,,##0",
            unexpected(',', 12),
            "unexpected ',' at byte 12 in pattern",
        ),
        // 位置はバイト単位（`¤` は 2 バイトなので `%` の位置は 7）
        (
            "¤#,##0%",
            unexpected('%', 7),
            "unexpected '%' at byte 7 in pattern",
        ),
        (
            "'x#,##0",
            PatternError::UnterminatedQuote,
            "unterminated ' in pattern",
        ),
        (
            "¤",
            PatternError::NoDigits,
            "pattern has no number part (such as #,##0)",
        ),
        (
            "",
            PatternError::NoDigits,
            "pattern has no number part (such as #,##0)",
        ),
    ];
    for (pat, want, msg) in currency {
        let e = CurrencyFormat::from_pattern(currency_pattern(pat)).unwrap_err();
        assert_eq!(e, want, "{pat}");
        assert_eq!(e.to_string(), msg, "{pat}");
        assert!(e.source().is_none(), "{pat}");
    }

    // 数値の書式文字列は数値部だけで、前後の文字と負のサブパターンを拒否する
    let number = [
        (
            "¤#,##0.###",
            unexpected('¤', 0),
            "unexpected '¤' at byte 0 in pattern",
        ),
        (
            "#,##0.### 'x'",
            unexpected(' ', 9),
            "unexpected ' ' at byte 9 in pattern",
        ),
        (
            "#,##0.###;-#,##0.###",
            unexpected(';', 9),
            "unexpected ';' at byte 9 in pattern",
        ),
        (
            "-#,##0",
            unexpected('-', 0),
            "unexpected '-' at byte 0 in pattern",
        ),
        (
            ",##0",
            unexpected(',', 0),
            "unexpected ',' at byte 0 in pattern",
        ),
        (
            "",
            PatternError::NoDigits,
            "pattern has no number part (such as #,##0)",
        ),
    ];
    for (pat, want, msg) in number {
        let e = NumberFormat::from_pattern(number_pattern(pat, 1)).unwrap_err();
        assert_eq!(e, want, "{pat}");
        assert_eq!(e.to_string(), msg, "{pat}");
        assert!(e.source().is_none(), "{pat}");
    }
}
