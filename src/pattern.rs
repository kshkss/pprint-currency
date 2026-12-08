//! 書式文字列（UTS #35 / ICU の DecimalFormat パターンと同じ構文）から書式を作る

use alloc::borrow::Cow;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::{CurrencyFormat, CurrencyParams, FormatError, Grouping, NumberFormat, NumberParams};

/// A number pattern and the symbols to put in it, passed to [`NumberFormat::from_pattern`].
///
/// The pattern sets the grouping size. In it, `.` and `,` are placeholders, replaced by `decimal`
/// (the decimal separator) and `group` (the grouping separator). A negative value is written as
/// `minus_sign` followed by the number part.
///
/// The pattern can contain only a number part, such as `"#,##0.###"`; a prefix, a suffix or a
/// negative pattern (after `;`) is not allowed. `#` and `0` in the number part, and the order they
/// must appear in, work as in [`CurrencyPattern`]. The number of fraction digits comes from
/// `frac_digits`, not from the pattern. A pattern whose number part has no `,`, such as `"#0.###"`,
/// does not define a grouping size and fails with
/// [`PatternError::Format`]`(`[`FormatError::GroupingZero`]`)`.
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
    /// The pattern, such as `"#,##0.###"`.
    pub pattern: &'a str,
    /// The decimal separator, which replaces `.`.
    pub decimal: Cow<'a, str>,
    /// The grouping separator, which replaces `,`.
    pub group: Cow<'a, str>,
    /// The minus sign written before negative values.
    pub minus_sign: Cow<'a, str>,
    /// Groups the integer part only when it has at least this many digits plus the primary group
    /// size. At least 1.
    pub min_grouping: u8,
    /// The number of fraction digits (the scale of the value). At most 19.
    pub frac_digits: u8,
}

/// A currency pattern and the symbols to put in it, passed to [`CurrencyFormat::from_pattern`].
///
/// The pattern sets the grouping size and the characters before and after the number part. For
/// example, `"#,##0.00 ¤"` puts a space and the currency symbol (` ¤`) after the number part
/// `#,##0.00`. In the number part, `#` and `0` each stand for one digit, and `,` marks where a
/// grouping separator goes. The integer part `#,##0` has three digits (`##0`) after its last `,`,
/// so digits are grouped by threes. When the rightmost group differs in size from the groups to its
/// left, as in Indian grouping, write `#,##,##0` (3 digits on the right, 2 to the left). Filled with
/// the decimal separator `","`, the grouping separator `"."` and the currency symbol `"€"`, this
/// pattern writes 123456 with 2 fraction digits as `1.234,56 €`.
///
/// Some characters in a pattern are pattern characters: they specify the format and are not
/// written as they are. These characters and their meanings are:
///
/// - `#`, `0`, `,`, `.`: make up the number part, such as `#,##0.00`. `,` marks where the grouping
///   separator goes and `.` where the decimal separator goes; in the output they are replaced by
///   `group` and `decimal`.
/// - `-`: replaced by `minus_sign`.
/// - `¤`: replaced by `currency_symbol`. A run of them, such as `¤¤`, is a single currency symbol.
/// - `;`: separates the positive pattern from the negative pattern.
/// - `'`: quotes characters.
/// - `%`, `‰`, `E`, `*`, `+`, `@`, `1` to `9`: not supported. They always fail with
///   [`PatternError::Unexpected`].
///
/// All other characters, including spaces, are written as they are.
///
/// To write a pattern character as it is, quote it with `'`. For example, `'%'` is written as `%`,
/// and `'¤'` as `¤`. A `'` itself is written as `''`, both inside and outside quotes.
///
/// In the number part, `#` and `0` each count as one digit for the grouping size. In the integer
/// part, the number of `0`s is the minimum number of integer digits (`min_int_digits` in
/// [`CurrencyParams`]): a shorter integer part is padded with leading zeros, which are grouped like
/// other digits. With `"0,000"` and no fraction digits, 5 is written as `0,005`; with `"#,##0"`, as
/// `5`. In the fraction part, `#` and `0` are not distinguished: the number of fraction digits comes
/// from `frac_digits`, not from the pattern.
///
/// The number part is restricted. In the integer part, `#` must come before `0`, and there must be
/// at least one `0`. In the fraction part, `0` must come before `#`, as in `"#,##0.0#"`. Patterns
/// that break this order, such as `"#,#0#"`, `"#,##0.#0"` and `"#,##"`, fail. The integer part can
/// have at most 255 `0`s; the 256th `0` fails with [`PatternError::Unexpected`]. A `,` must have a
/// `#` or `0` on each side: patterns such as `"#,,##0"`, `"#,##0,"` and `",##0"` fail with
/// [`PatternError::Unexpected`] at that `,`. A pattern whose number part has no `,`, such as
/// `"¤#0.00"`, does not define a grouping size and fails with
/// [`PatternError::Format`]`(`[`FormatError::GroupingZero`]`)`.
///
/// A negative pattern can follow `;`, as in `"¤#,##0.00;(¤#,##0.00)"`. Only its prefix and suffix
/// are used; the grouping size comes from the positive pattern. Without `;`, a negative value is
/// written as `minus_sign` followed by the positive pattern.
///
/// `¤` is replaced by `currency_symbol` as it is, and no space is added between the symbol and the
/// digits. If a space is needed, put it in the pattern (such as `"¤ #,##0.00"`) or in the currency
/// symbol (such as `"USD "`).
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
    /// The pattern, such as `"#,##0.00 ¤"` or `"¤#,##0.00;(¤#,##0.00)"`.
    pub pattern: &'a str,
    /// The currency symbol, which replaces `¤`.
    pub currency_symbol: Cow<'a, str>,
    /// The decimal separator, which replaces `.`.
    pub decimal: Cow<'a, str>,
    /// The grouping separator, which replaces `,`.
    pub group: Cow<'a, str>,
    /// The minus sign, which replaces `-`. Without a negative pattern, it is also written before
    /// negative values.
    pub minus_sign: Cow<'a, str>,
    /// Groups the integer part only when it has at least this many digits plus the primary group
    /// size. At least 1.
    pub min_grouping: u8,
    /// The number of fraction digits (the scale of the value). At most 19.
    pub frac_digits: u8,
}

/// The error returned when a format cannot be built from a pattern.
///
/// Returned by [`NumberFormat::from_pattern`] / [`CurrencyFormat::from_pattern`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PatternError {
    /// The pattern has the character `ch` at byte offset `pos`, where it is not allowed.
    Unexpected { ch: char, pos: usize },
    /// A `'` in the pattern is not closed.
    UnterminatedQuote,
    /// The pattern has no number part (such as `#,##0`, which contains a `0`).
    NoDigits,
    /// The grouping size or a given part is out of range.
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
    /// Creates a number format from a pattern.
    ///
    /// The pattern rules are described in [`NumberPattern`].
    ///
    /// # Errors
    ///
    /// Returns an error if:
    ///
    /// - the pattern contains an unsupported character (`%`, `E` for exponents, `*` for padding,
    ///   any character after the number part, and so on): [`PatternError::Unexpected`]
    /// - the integer part has more than 255 `0`s: [`PatternError::Unexpected`] at the 256th `0`
    /// - a `,` does not have a `#` or `0` on each side: [`PatternError::Unexpected`] at that `,`
    /// - a `'` is not closed: [`PatternError::UnterminatedQuote`]
    /// - there is no number part (such as `#,##0`, which contains a `0`): [`PatternError::NoDigits`]
    /// - the number part has no `,`, or a part is out of range (the same conditions as
    ///   [`NumberFormat::new`]): [`PatternError::Format`], wrapping a [`FormatError`]
    ///
    /// ```
    /// use pprint_currency::{FormatError, NumberFormat, NumberPattern, PatternError};
    ///
    /// let p = |pattern| NumberPattern {
    ///     pattern,
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     minus_sign: "-".into(),
    ///     min_grouping: 1,
    ///     frac_digits: 2,
    /// };
    /// assert_eq!(
    ///     NumberFormat::from_pattern(p("#,##0%")).unwrap_err(),
    ///     PatternError::Unexpected { ch: '%', pos: 5 }
    /// );
    /// // No `,`, so no grouping size
    /// assert_eq!(
    ///     NumberFormat::from_pattern(p("#0.###")).unwrap_err(),
    ///     PatternError::Format(FormatError::GroupingZero)
    /// );
    /// ```
    pub fn from_pattern(p: NumberPattern<'a>) -> Result<Self, PatternError> {
        let mut s = Scanner::new(p.pattern);
        let (grouping, min_int_digits) = s.number()?;
        if let Some((pos, ch)) = s.peek() {
            return Err(PatternError::Unexpected { ch, pos });
        }
        Ok(NumberFormat::new(NumberParams {
            decimal: p.decimal,
            group: p.group,
            grouping,
            min_grouping: p.min_grouping,
            min_int_digits,
            frac_digits: p.frac_digits,
            minus_sign: p.minus_sign,
        })?)
    }
}

impl<'a> CurrencyFormat<'a> {
    /// Creates a currency format from a pattern.
    ///
    /// The pattern rules are described in [`CurrencyPattern`].
    ///
    /// # Errors
    ///
    /// Returns an error if:
    ///
    /// - the pattern contains an unsupported character (`%`, `E` for exponents, `*` for padding,
    ///   and so on): [`PatternError::Unexpected`]
    /// - the integer part has more than 255 `0`s: [`PatternError::Unexpected`] at the 256th `0`
    /// - a `,` does not have a `#` or `0` on each side: [`PatternError::Unexpected`] at that `,`
    /// - a `'` is not closed: [`PatternError::UnterminatedQuote`]
    /// - there is no number part (such as `#,##0`, which contains a `0`): [`PatternError::NoDigits`]
    /// - the number part has no `,`, or a part is out of range (the same conditions as
    ///   [`CurrencyFormat::new`]): [`PatternError::Format`], wrapping a [`FormatError`]
    ///
    /// ```
    /// use pprint_currency::{CurrencyFormat, CurrencyPattern, FormatError, PatternError};
    ///
    /// let p = |pattern| CurrencyPattern {
    ///     pattern,
    ///     currency_symbol: "$".into(),
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     minus_sign: "-".into(),
    ///     min_grouping: 1,
    ///     frac_digits: 2,
    /// };
    /// assert_eq!(
    ///     CurrencyFormat::from_pattern(p("'USD #,##0.00")).unwrap_err(),
    ///     PatternError::UnterminatedQuote
    /// );
    /// // No `,`, so no grouping size
    /// assert_eq!(
    ///     CurrencyFormat::from_pattern(p("¤#0.00")).unwrap_err(),
    ///     PatternError::Format(FormatError::GroupingZero)
    /// );
    /// ```
    pub fn from_pattern(p: CurrencyPattern<'a>) -> Result<Self, PatternError> {
        let (symbol, minus) = (&*p.currency_symbol, &*p.minus_sign);
        let mut s = Scanner::new(p.pattern);
        let pos_prefix = s.affix(symbol, minus, Side::Prefix)?;
        let (grouping, min_int_digits) = s.number()?;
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
            min_int_digits,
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

    /// 数値部（`[#,]* 0 [0,]* ('.' 0* #*)?`）を読み、グループ幅と整数部の最小桁数（`0` の数）を返す
    fn number(&mut self) -> Result<(Grouping, u8), PatternError> {
        let start = self.pos;
        let mut zeros: u8 = 0;
        let mut prev: Option<char> = None;
        while let Some((pos, c)) = self.peek() {
            match c {
                '#' if zeros == 0 => {}
                // 最小桁数は u8 なので、256 個目の `0` は受け付けない
                '0' => {
                    zeros = zeros
                        .checked_add(1)
                        .ok_or(PatternError::Unexpected { ch: c, pos })?;
                }
                // `,` は両側に `#` か `0` があるときだけ書ける（空のグループを作らない）
                ',' if matches!(prev, None | Some(',')) => {
                    return Err(PatternError::Unexpected { ch: c, pos });
                }
                ',' => {}
                '#' | '1'..='9' | '@' => return Err(PatternError::Unexpected { ch: c, pos }),
                _ => break,
            }
            prev = Some(c);
            self.next();
        }
        if prev == Some(',') {
            // 末尾の `,`（`,` は 1 バイト）
            return Err(PatternError::Unexpected {
                ch: ',',
                pos: self.pos - 1,
            });
        }
        if zeros == 0 {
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
        Ok((grouping(integer), zeros))
    }
}

/// 整数部（例: `"#,##,##0"`）のグループ幅。空のグループは `Scanner::number` で弾いてある。
/// `,` が無ければ幅 0 を返す（`new` で `FormatError::GroupingZero` になる）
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
