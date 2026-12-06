//! 書式文字列（CLDR と同じ構文）から作る書式
use pprint_currency::{
    CurrencyFormat, CurrencyPattern, FormatError, NumberFormat, NumberPattern, PatternError,
};

fn cur<'a>(
    pattern: &'a str,
    symbol: &'a str,
    decimal: &'a str,
    group: &'a str,
    frac_digits: u8,
) -> CurrencyPattern<'a> {
    CurrencyPattern {
        pattern,
        currency_symbol: symbol.into(),
        decimal: decimal.into(),
        group: group.into(),
        minus_sign: "-".into(),
        min_grouping: 1,
        frac_digits,
    }
}

fn num(pattern: &str, frac_digits: u8) -> NumberPattern<'_> {
    NumberPattern {
        pattern,
        decimal: ".".into(),
        group: ",".into(),
        minus_sign: "-".into(),
        min_grouping: 1,
        frac_digits,
    }
}

fn fmt_cur(p: CurrencyPattern, v: i64) -> String {
    CurrencyFormat::from_pattern(p).unwrap().format_i64(v)
}

fn cur_err(p: CurrencyPattern) -> PatternError {
    CurrencyFormat::from_pattern(p).unwrap_err()
}

fn num_err(p: NumberPattern) -> PatternError {
    NumberFormat::from_pattern(p).unwrap_err()
}

fn unexpected(ch: char, pos: usize) -> PatternError {
    PatternError::Unexpected { ch, pos }
}

#[test]
fn currency_symbol_is_inserted_as_is() {
    assert_eq!(
        fmt_cur(cur("¤#,##0.00", "CHF", ".", ",", 2), 100),
        "CHF1.00"
    );
    assert_eq!(
        fmt_cur(cur("¤#,##0.00", "CHF\u{a0}", ".", ",", 2), 100),
        "CHF\u{a0}1.00"
    );
}

#[test]
fn currency_sign_run_is_one_symbol() {
    let want = fmt_cur(cur("¤#,##0.00", "$", ".", ",", 2), -123456);
    for pat in ["¤¤#,##0.00", "¤¤¤#,##0.00", "¤¤¤¤¤#,##0.00"] {
        assert_eq!(fmt_cur(cur(pat, "$", ".", ",", 2), -123456), want, "{pat}");
    }
}

#[test]
fn quoted_literals() {
    assert_eq!(fmt_cur(cur("'x'#,##0", "$", ".", ",", 0), -5), "-x5");
    assert_eq!(fmt_cur(cur("#,##0''", "$", ".", ",", 0), 5), "5'");
    assert_eq!(fmt_cur(cur("'a;b'#,##0", "$", ".", ",", 0), 5), "a;b5");
    assert_eq!(fmt_cur(cur("#,##0'%'", "$", ".", ",", 0), 5), "5%");
    assert_eq!(
        fmt_cur(cur("'o''clock'#,##0", "$", ".", ",", 0), 5),
        "o'clock5"
    );
}

/// 整数部の 0 の数が最小桁数になる。期待値は ICU 78.3（Node の Intl.NumberFormat、minimumIntegerDigits）の出力
#[test]
fn integer_zeros_pad_with_grouping() {
    let n = |pattern, v| {
        NumberFormat::from_pattern(num(pattern, 0))
            .unwrap()
            .format_i64(v)
    };
    assert_eq!(n("#,##0", 5), "5");
    assert_eq!(n("0,000", 0), "0,000");
    assert_eq!(n("0,000", 5), "0,005");
    assert_eq!(n("0,000", 12345), "12,345");
    assert_eq!(n("00,000", 1234), "01,234");
    assert_eq!(n("#,000", 5), "005");
    assert_eq!(n("00,000,000", 5), "00,000,005");
    assert_eq!(n("00,000,000", 12345), "00,012,345");
    assert_eq!(n("0,00,00,000", 5), "0,00,00,005");
    assert_eq!(n("0,000", -5), "-0,005");

    // min_grouping の判定も、0 で埋めた後の桁数で行う
    let mg2 = |pattern, v| {
        NumberFormat::from_pattern(NumberPattern {
            min_grouping: 2,
            ..num(pattern, 0)
        })
        .unwrap()
        .format_i64(v)
    };
    assert_eq!(mg2("0,000", 5), "0005");
    assert_eq!(mg2("0,000", 1234), "1234");
    assert_eq!(mg2("00,000", 5), "00,005");

    // 小数部と通貨の前後の文字列はそのまま
    let usd = || cur("¤0,000.00;(¤0,000.00)", "$", ".", ",", 2);
    assert_eq!(fmt_cur(usd(), 5), "$0,000.05");
    assert_eq!(fmt_cur(usd(), -123456), "($1,234.56)");
    // 負のパターンの数値部は使わない（最小桁数も正のパターンから取る）
    let neg = || cur("¤#,##0.00;-¤0,000.00", "$", ".", ",", 2);
    assert_eq!(fmt_cur(neg(), -5), "-$0.05");
}

#[test]
fn number_pattern_rejects_affixes_and_subpatterns() {
    assert_eq!(num_err(num("¤#,##0.###", 0)), unexpected('¤', 0));
    assert_eq!(num_err(num("#,##0.### 'x'", 0)), unexpected(' ', 9));
    assert_eq!(num_err(num("#,##0.###;-#,##0.###", 0)), unexpected(';', 9));
    assert_eq!(num_err(num("-#,##0", 0)), unexpected('-', 0));
}

#[test]
fn rejects_uninterpretable_chars() {
    let e = |pat| cur_err(cur(pat, "$", ".", ",", 2));
    assert_eq!(e("#,##0%"), unexpected('%', 5));
    assert_eq!(e("#,##0.00‰"), unexpected('‰', 8));
    assert_eq!(e("*x#,##0"), unexpected('*', 0));
    assert_eq!(e("+#,##0"), unexpected('+', 0));
    assert_eq!(e("@@#"), unexpected('@', 0));
    assert_eq!(e("#,##0E0"), unexpected('E', 5));
    assert_eq!(e("#,##0.0,0"), unexpected(',', 7));
    assert_eq!(e("#,##5"), unexpected('5', 4));
    assert_eq!(e("#,##0.0.0"), unexpected('.', 7));
    assert_eq!(e("¤#,##0;-¤#,##0;x"), unexpected(';', 16));
    // 位置はバイト単位（`¤` は 2 バイトなので `%` の位置は 7）
    assert_eq!(e("¤#,##0%"), unexpected('%', 7));
}

#[test]
fn rejects_other_errors() {
    let e = |pat| cur_err(cur(pat, "$", ".", ",", 2));
    assert_eq!(e("'x#,##0"), PatternError::UnterminatedQuote);
    assert_eq!(e("¤"), PatternError::NoDigits);
    assert_eq!(e(""), PatternError::NoDigits);
    assert_eq!(num_err(num("", 0)), PatternError::NoDigits);
}

/// `,` が無い数値部はグループ幅を決めず、幅 20 以上（256 以上を含む）は大きすぎる。数値と通貨の両方で
#[test]
fn rejects_grouping_out_of_range() {
    let wide = |n: usize| format!("#,{}0", "#".repeat(n - 1));
    let cases = [
        ("#0.###".to_owned(), FormatError::GroupingZero),
        ("0".to_owned(), FormatError::GroupingZero),
        (wide(20), FormatError::GroupingTooLarge),
        (wide(256), FormatError::GroupingTooLarge),
        (wide(300), FormatError::GroupingTooLarge),
    ];
    for (pat, want) in cases {
        assert_eq!(
            num_err(num(&pat, 2)),
            PatternError::Format(want),
            "number {pat}"
        );
        assert_eq!(
            cur_err(cur(&pat, "$", ".", ",", 2)),
            PatternError::Format(want),
            "currency {pat}"
        );
    }
}

/// エラーの `Display` は英語のメッセージ。`PatternError::Format` の `source()` は中の `FormatError`
#[test]
fn error_messages() {
    use std::error::Error;

    let format_errors = [
        (
            FormatError::FracDigitsTooLarge,
            "frac_digits must be 19 or less",
        ),
        (
            FormatError::MinGroupingZero,
            "min_grouping must be 1 or more",
        ),
        (
            FormatError::MinIntDigitsZero,
            "min_int_digits must be 1 or more",
        ),
        (
            FormatError::GroupingZero,
            "grouping width must be 1 or more",
        ),
        (
            FormatError::GroupingTooLarge,
            "grouping width must be 19 or less",
        ),
    ];
    for (e, msg) in format_errors {
        assert_eq!(e.to_string(), msg);
        assert!(e.source().is_none());
        let wrapped = PatternError::Format(e);
        assert_eq!(wrapped.to_string(), msg);
        let source = wrapped.source().unwrap();
        assert_eq!(source.downcast_ref::<FormatError>(), Some(&e));
    }

    let e = cur_err(cur("¤#,##0%", "$", ".", ",", 2));
    assert_eq!(e.to_string(), "unexpected '%' at byte 7 in pattern");
    assert!(e.source().is_none());
    assert_eq!(
        PatternError::UnterminatedQuote.to_string(),
        "unterminated ' in pattern"
    );
    assert_eq!(
        PatternError::NoDigits.to_string(),
        "pattern has no number part (such as #,##0)"
    );
}
