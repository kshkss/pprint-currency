//! 書式文字列（UTS #35 / ICU の DecimalFormat パターンと同じ構文）から書式を作る

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{CurrencyFormat, CurrencyParams, FormatError, Grouping, NumberFormat, NumberParams};

/// 数値の書式文字列と、そこに入れる記号。[`NumberFormat::from_pattern`] に渡す。
///
/// 書式文字列は区切りの幅を決める。中の `.` と `,` はプレースホルダで、それぞれ `decimal`（小数点）と
/// `group`（桁区切り）に置き換わる。負の数は `minus_sign` の後に数値部を続けたものになる。
///
/// 書けるのは数値部（例: `"#,##0.###"`）だけで、前後の文字や負の数の書式（`;` 以降）は書けない。
/// 数値部の `#` と `0` の扱いと並び順の制限は [`CurrencyPattern`] と同じ。小数部の桁数は書式文字列ではなく `frac_digits` で決まる。数値部に `,` が無い書式文字列（例: `"#0.###"`）は
/// 区切りの幅が決まらないので、[`PatternError::Format`]`(`[`FormatError::GroupingZero`]`)` になる。
///
/// ```
/// use pprint_currency::{NumberFormat, NumberPattern};
///
/// let de = NumberFormat::from_pattern(NumberPattern {
///     pattern: "#,##0.###",
///     decimal: ",".into(),
///     group: ".".into(),
///     minus_sign: "-".into(),
///     min_grouping: 1,
///     frac_digits: 2,
/// })
/// .unwrap();
/// assert_eq!(de.format_i64(-123456), "-1.234,56");
/// ```
#[derive(Debug, Clone)]
pub struct NumberPattern<'a> {
    /// 書式文字列（例: `"#,##0.###"`）。
    pub pattern: &'a str,
    /// `.` の位置に入れる小数点。
    pub decimal: Cow<'a, str>,
    /// `,` の位置に入れる桁区切り。
    pub group: Cow<'a, str>,
    /// 負の数の先頭に付ける負符号。
    pub minus_sign: Cow<'a, str>,
    /// 整数部がこの桁数＋第1グループの幅以上のときだけ区切る。1 以上。
    pub min_grouping: u8,
    /// 小数桁数（値のスケール）。19 以下。
    pub frac_digits: u8,
}

/// 通貨の書式文字列と、そこに入れる記号。[`CurrencyFormat::from_pattern`] に渡す。
///
/// 書式文字列は、区切りの幅と、数値部の前後に付ける文字を決める。たとえば `"#,##0.00 ¤"` は、数値部
/// `#,##0.00` の後ろに、空白と通貨記号 ` ¤` を付ける書式になる。数値部の `#` と `0` はどちらも 1 桁を表し、
/// `,` は桁区切りの位置を表す。整数部 `#,##0` では、最後の `,` より右に 3 桁（`##0`）あるので、
/// 3 桁ごとに区切る。インド式のように右端とそれより左で幅が違うときは、`#,##,##0` のように書く
/// （右端 3 桁、それより左は 2 桁）。この書式に小数点 `","`、桁区切り `"."`、
/// 通貨記号 `"€"` を入れると、小数 2 桁の 123456 は `1.234,56 €` になる。
///
/// 書式文字列の中には、書式を指定する文字として解釈され、書いたとおりには出ない文字がある。
/// その文字と意味は次のとおり。
///
/// - `#`・`0`・`,`・`.`: 数値部（例: `#,##0.00`）を作る。`,` は桁区切りの位置、`.` は小数点の位置を表し、
///   出力ではそれぞれ `group`（桁区切り）と `decimal`（小数点）に置き換わる。
/// - `-`: `minus_sign`（負符号）に置き換わる。
/// - `¤`: `currency_symbol`（通貨記号）に置き換わる。いくつ続いても（`¤¤` など）1 つの通貨記号になる。
/// - `;`: 正の数の書式と負の数の書式を区切る。
/// - `'`: 囲んだ文字をエスケープする。
/// - `%`・`‰`・`E`・`*`・`+`・`@`・`1`〜`9`: 書けない。書くと必ず [`PatternError::Unexpected`] になる。
///
/// これら以外の文字は、空白も含めて書いたとおりに出る。
///
/// 書式を指定する文字を書いたとおりに出すには、`'` で囲んでエスケープする。たとえば `'%'` は `%`、
/// `'¤'` は `¤` という文字になる。`'` 自体は、囲みの外でも中でも `''` と書く。
///
/// 数値部では `#` と `0` を区別しない。どちらも区切りの幅を数えるための 1 桁にすぎず、`0` を並べても
/// 0 で埋めることはない（`"0,000"` でも、小数 0 桁の 5 は `0,005` ではなく `5` になる）。ただし並び順には
/// 制限があり、整数部では `#` を `0` より前に書いて `0` を 1 つ以上含め、小数部では `0` を `#` より前に書く
/// （例: `"#,##0.0#"`）。この順に合わない書式文字列（例: `"#,#0#"`、`"#,##0.#0"`、`"#,##"`）はエラーになる。
/// 小数部の桁数は書式文字列ではなく `frac_digits` で決まる。数値部に `,` が無い書式文字列（例: `"¤#0.00"`）は
/// 区切りの幅が決まらないので、[`PatternError::Format`]`(`[`FormatError::GroupingZero`]`)` になる。
///
/// `;` の後に負の数の書式を書ける（例: `"¤#,##0.00;(¤#,##0.00)"`）。負の数の書式からは前後の文字だけを使い、
/// 区切りの幅は正の数の書式から取る。`;` が無ければ、負の数は `minus_sign` の後に正の数の書式を続けたものになる。
///
/// `¤` には `currency_symbol` がそのまま入り、記号と数字の間に空白は足されない。空白が要るときは、
/// 書式文字列（例: `"¤ #,##0.00"`）か通貨記号（例: `"USD "`）に含める。
///
/// ```
/// use pprint_currency::{CurrencyFormat, CurrencyPattern};
///
/// let chf = CurrencyFormat::from_pattern(CurrencyPattern {
///     pattern: "¤ #,##0.00;¤-#,##0.00",
///     currency_symbol: "CHF".into(),
///     decimal: ".".into(),
///     group: "’".into(),
///     minus_sign: "-".into(),
///     min_grouping: 1,
///     frac_digits: 2,
/// })
/// .unwrap();
/// assert_eq!(chf.format_i64(123456), "CHF 1’234.56");
/// assert_eq!(chf.format_i64(-123456), "CHF-1’234.56");
/// ```
#[derive(Debug, Clone)]
pub struct CurrencyPattern<'a> {
    /// 書式文字列（例: `"#,##0.00 ¤"`、`"¤#,##0.00;(¤#,##0.00)"`）。
    pub pattern: &'a str,
    /// `¤` の位置に入れる通貨記号。
    pub currency_symbol: Cow<'a, str>,
    /// `.` の位置に入れる小数点。
    pub decimal: Cow<'a, str>,
    /// `,` の位置に入れる桁区切り。
    pub group: Cow<'a, str>,
    /// `-` の位置に入れる負符号。`;` が無い書式文字列では、負の数の先頭にも付く。
    pub minus_sign: Cow<'a, str>,
    /// 整数部がこの桁数＋第1グループの幅以上のときだけ区切る。1 以上。
    pub min_grouping: u8,
    /// 小数桁数（値のスケール）。19 以下。
    pub frac_digits: u8,
}

/// 書式文字列から書式を作れなかったときのエラー。
///
/// [`NumberFormat::from_pattern`] / [`CurrencyFormat::from_pattern`] が返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternError {
    /// 書式文字列に解釈できない文字 `ch` がある。`pos` は書式文字列の中のバイト位置。
    Unexpected { ch: char, pos: usize },
    /// 書式文字列の `'` が閉じていない。
    UnterminatedQuote,
    /// 書式文字列に数値部（`0` を含む `#,##0` のような部分）が無い。
    NoDigits,
    /// 区切りの幅か、渡した値が範囲外。
    Format(FormatError),
}

impl core::fmt::Display for PatternError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PatternError::Unexpected { ch, pos } => {
                write!(f, "unexpected {ch:?} at byte {pos} in pattern")
            }
            PatternError::UnterminatedQuote => f.write_str("unterminated ' in pattern"),
            PatternError::NoDigits => f.write_str("pattern has no number part (such as #,##0)"),
            PatternError::Format(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for PatternError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            PatternError::Format(e) => Some(e),
            _ => None,
        }
    }
}

impl From<FormatError> for PatternError {
    fn from(e: FormatError) -> Self {
        PatternError::Format(e)
    }
}

impl<'a> NumberFormat<'a> {
    /// 書式文字列から数値の書式を作る。
    ///
    /// 書式文字列の規則は [`NumberPattern`] にある。
    ///
    /// # Errors
    ///
    /// - 解釈できない文字がある（`%`、指数の `E`、パディングの `*`、数値部の後ろの文字など）:
    ///   [`PatternError::Unexpected`]
    /// - `'` が閉じていない: [`PatternError::UnterminatedQuote`]
    /// - 数値部（`0` を含む `#,##0` のような部分）が無い: [`PatternError::NoDigits`]
    /// - 数値部に `,` が無い、または値が範囲外（[`NumberFormat::new`] と同じ条件）:
    ///   [`PatternError::Format`]（中身は [`FormatError`]）
    pub fn from_pattern(p: NumberPattern<'a>) -> Result<Self, PatternError> {
        let mut s = Scanner::new(p.pattern);
        let grouping = s.number()?;
        if let Some((pos, ch)) = s.peek() {
            return Err(PatternError::Unexpected { ch, pos });
        }
        Ok(NumberFormat::new(NumberParams {
            decimal: p.decimal,
            group: p.group,
            grouping,
            min_grouping: p.min_grouping,
            frac_digits: p.frac_digits,
            minus_sign: p.minus_sign,
        })?)
    }
}

impl<'a> CurrencyFormat<'a> {
    /// 書式文字列から通貨の書式を作る。
    ///
    /// 書式文字列の規則は [`CurrencyPattern`] にある。
    ///
    /// # Errors
    ///
    /// - 解釈できない文字がある（`%`、指数の `E`、パディングの `*` など）: [`PatternError::Unexpected`]
    /// - `'` が閉じていない: [`PatternError::UnterminatedQuote`]
    /// - 数値部（`0` を含む `#,##0` のような部分）が無い: [`PatternError::NoDigits`]
    /// - 数値部に `,` が無い、または値が範囲外（[`CurrencyFormat::new`] と同じ条件）:
    ///   [`PatternError::Format`]（中身は [`FormatError`]）
    pub fn from_pattern(p: CurrencyPattern<'a>) -> Result<Self, PatternError> {
        let (symbol, minus) = (&*p.currency_symbol, &*p.minus_sign);
        let mut s = Scanner::new(p.pattern);
        let pos_prefix = s.affix(symbol, minus, Side::Prefix)?;
        let grouping = s.number()?;
        let pos_suffix = s.affix(symbol, minus, Side::Suffix)?;
        let (neg_prefix, neg_suffix) = if s.peek().is_some() {
            s.next(); // ';'
            let prefix = s.affix(symbol, minus, Side::Prefix)?;
            s.number()?; // 区切り方は正の数の書式から取る（UTS #35）
            let suffix = s.affix(symbol, minus, Side::Suffix)?;
            if let Some((pos, ch)) = s.peek() {
                return Err(PatternError::Unexpected { ch, pos });
            }
            (prefix, suffix)
        } else {
            (format!("{minus}{pos_prefix}"), pos_suffix.clone())
        };
        Ok(CurrencyFormat::new(CurrencyParams {
            decimal: p.decimal,
            group: p.group,
            grouping,
            min_grouping: p.min_grouping,
            frac_digits: p.frac_digits,
            positive_prefix: pos_prefix.into(),
            positive_suffix: pos_suffix.into(),
            negative_prefix: neg_prefix.into(),
            negative_suffix: neg_suffix.into(),
        })?)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Prefix,
    Suffix,
}

/// 構文上の意味を持つ文字（UTS #35）。前後の文字の中で、これ以外は書いたとおりの文字として扱う
fn is_special(c: char) -> bool {
    matches!(
        c,
        '0'..='9' | '@' | '#' | '.' | ',' | 'E' | '+' | '%' | '‰' | '*' | '\'' | ';' | '¤' | '-'
    )
}

struct Scanner<'s> {
    src: &'s str,
    pos: usize,
}

impl<'s> Scanner<'s> {
    fn new(src: &'s str) -> Self {
        Scanner { src, pos: 0 }
    }

    fn peek(&self) -> Option<(usize, char)> {
        self.src[self.pos..].chars().next().map(|c| (self.pos, c))
    }

    fn next(&mut self) -> Option<(usize, char)> {
        let r = self.peek();
        if let Some((_, c)) = r {
            self.pos += c.len_utf8();
        }
        r
    }

    /// 前後の文字を、記号を置き換えながら読む。
    /// 前の文字は数値部（`#` `0` `,`）の手前まで、後の文字は `;` か終わりまで
    fn affix(&mut self, symbol: &str, minus: &str, side: Side) -> Result<String, PatternError> {
        let mut out = String::new();
        // 数値部の直後の E は指数の書式
        // まとめるには let chains（Rust 1.88〜）が要るので、ネストのままにする
        #[allow(clippy::collapsible_if)]
        if side == Side::Suffix {
            if let Some((pos, 'E')) = self.peek() {
                return Err(PatternError::Unexpected { ch: 'E', pos });
            }
        }
        while let Some((pos, c)) = self.peek() {
            match c {
                '#' | '0' | ',' if side == Side::Prefix => return Ok(out),
                ';' if side == Side::Suffix => return Ok(out),
                '\'' => {
                    self.next();
                    self.quoted(&mut out)?;
                }
                '¤' => {
                    while let Some((_, '¤')) = self.peek() {
                        self.next();
                    }
                    out.push_str(symbol);
                }
                '-' => {
                    self.next();
                    out.push_str(minus);
                }
                c if is_special(c) => return Err(PatternError::Unexpected { ch: c, pos }),
                c => {
                    self.next();
                    out.push(c);
                }
            }
        }
        match side {
            Side::Prefix => Err(PatternError::NoDigits),
            Side::Suffix => Ok(out),
        }
    }

    /// 開きの `'` の後から読む。`''` は `'` 1 文字
    fn quoted(&mut self, out: &mut String) -> Result<(), PatternError> {
        if let Some((_, '\'')) = self.peek() {
            self.next();
            out.push('\'');
            return Ok(());
        }
        loop {
            match self.next() {
                None => return Err(PatternError::UnterminatedQuote),
                Some((_, '\'')) => {
                    if let Some((_, '\'')) = self.peek() {
                        self.next();
                        out.push('\'');
                    } else {
                        return Ok(());
                    }
                }
                Some((_, c)) => out.push(c),
            }
        }
    }

    /// 数値部（`[#,]* 0 [0,]* ('.' 0* #*)?`）を読み、グループ幅を返す
    fn number(&mut self) -> Result<Grouping, PatternError> {
        let start = self.pos;
        let mut seen_zero = false;
        while let Some((pos, c)) = self.peek() {
            match c {
                '#' if !seen_zero => {}
                '0' => seen_zero = true,
                ',' => {}
                '#' | '1'..='9' | '@' => return Err(PatternError::Unexpected { ch: c, pos }),
                _ => break,
            }
            self.next();
        }
        if !seen_zero {
            return Err(match self.peek() {
                Some((pos, ch)) => PatternError::Unexpected { ch, pos },
                None => PatternError::NoDigits,
            });
        }
        let integer = &self.src[start..self.pos];
        if let Some((_, '.')) = self.peek() {
            self.next();
            let mut seen_hash = false;
            while let Some((pos, c)) = self.peek() {
                match c {
                    '0' if !seen_hash => {}
                    '#' => seen_hash = true,
                    '0'..='9' | ',' | '.' | '@' => {
                        return Err(PatternError::Unexpected { ch: c, pos });
                    }
                    _ => break,
                }
                self.next();
            }
        }
        Ok(grouping(integer))
    }
}

/// 整数部（例: `"#,##,##0"`）のグループ幅。`,` が無ければ幅 0 を返す（`new` で `FormatError::GroupingZero` になる）
fn grouping(integer: &str) -> Grouping {
    let parts: Vec<&str> = integer.split(',').collect();
    let n = parts.len();
    if n < 2 {
        return Grouping::new(0, 0);
    }
    let width = |s: &str| u8::try_from(s.len()).unwrap_or(u8::MAX);
    let primary = width(parts[n - 1]);
    let secondary = if n >= 3 { width(parts[n - 2]) } else { primary };
    Grouping::new(primary, secondary)
}
