//! Formats fixed-point numbers represented as integers with locale-specific separators and symbols.
//!
//! There are two kinds of format: [`NumberFormat`] for plain numbers and [`CurrencyFormat`] for
//! currency amounts. A number format is defined by a decimal separator, a grouping separator and a
//! minus sign. A currency format is defined by the same separators plus a prefix and a suffix
//! (a currency symbol, parentheses and so on) for positive values and another pair for negative
//! values. A format is built either from its parts, given as [`NumberParams`] / [`CurrencyParams`],
//! or from a pattern and the symbols to put in it, given as [`NumberPattern`] / [`CurrencyPattern`].
//! The parts are validated when the format is built, so writing a value never fails.
//!
//! ```
//! use pprint_currency::{CurrencyFormat, CurrencyParams};
//!
//! let jpy = CurrencyFormat::new(CurrencyParams {
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     grouping: 3.into(),
//!     min_grouping: 1,
//!     min_int_digits: 1,
//!     frac_digits: 0,
//!     positive_prefix: "￥".into(),
//!     positive_suffix: "".into(),
//!     negative_prefix: "-￥".into(),
//!     negative_suffix: "".into(),
//! })?;
//! let mut s = String::new();
//! jpy.write_i64(&mut s, -1234567);
//! assert_eq!(s, "-￥1,234,567");
//! # Ok::<(), pprint_currency::FormatError>(())
//! ```
//!
//! # Representing values
//!
//! A value is passed as an integer (`i32` / `i64`) scaled by the number of fraction digits
//! (`frac_digits`). Digits are written in ASCII (`0` to `9`).
//!
//! ```
//! use pprint_currency::{FormatError, NumberFormat, NumberParams};
//!
//! let de = NumberParams {
//!     decimal: ",".into(),
//!     group: ".".into(),
//!     grouping: 3.into(),
//!     min_grouping: 1,
//!     min_int_digits: 1,
//!     frac_digits: 2,
//!     minus_sign: "-".into(),
//! };
//! let f = NumberFormat::new(de.clone())?;
//! // With 2 fraction digits, 1234.56 is passed as 123456 and 0.05 as 5
//! assert_eq!(f.format_i64(123456), "1.234,56");
//! assert_eq!(f.format_i32(5), "0,05");
//!
//! // Up to 19 fraction digits
//! let too_many = NumberParams {
//!     frac_digits: 20,
//!     ..de
//! };
//! assert_eq!(
//!     NumberFormat::new(too_many).unwrap_err(),
//!     FormatError::FracDigitsTooLarge
//! );
//! # Ok::<(), FormatError>(())
//! ```
//!
//! # Digit grouping
//!
//! The grouping size is given as a [`Grouping`]. Besides grouping by thousands, the rightmost group
//! can have a different size from the groups to its left, as in Indian grouping. With `min_grouping`,
//! short integer parts are left ungrouped.
//!
//! ```
//! use pprint_currency::{FormatError, NumberFormat, NumberParams};
//!
//! let p = NumberParams {
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     grouping: (3, 2).into(),
//!     min_grouping: 1,
//!     min_int_digits: 1,
//!     frac_digits: 0,
//!     minus_sign: "-".into(),
//! };
//! assert_eq!(
//!     NumberFormat::new(p.clone())?.format_i64(1234567),
//!     "12,34,567"
//! );
//!
//! // Grouped only when the integer part has at least
//! // min_grouping + primary group size (2 + 3 = 5) digits
//! let mg2 = NumberFormat::new(NumberParams {
//!     grouping: 3.into(),
//!     min_grouping: 2,
//!     ..p.clone()
//! })?;
//! assert_eq!(mg2.format_i64(1234), "1234");
//! assert_eq!(mg2.format_i64(12345), "12,345");
//!
//! // Group sizes are 1 to 19, and min_grouping is at least 1
//! let err = |p| NumberFormat::new(p).unwrap_err();
//! assert_eq!(
//!     err(NumberParams {
//!         grouping: 0.into(),
//!         ..p.clone()
//!     }),
//!     FormatError::GroupingZero
//! );
//! assert_eq!(
//!     err(NumberParams {
//!         grouping: 20.into(),
//!         ..p.clone()
//!     }),
//!     FormatError::GroupingTooLarge
//! );
//! assert_eq!(
//!     err(NumberParams {
//!         min_grouping: 0,
//!         ..p
//!     }),
//!     FormatError::MinGroupingZero
//! );
//! # Ok::<(), FormatError>(())
//! ```
//!
//! # Building formats from patterns
//!
//! The grouping size and the prefix and suffix of a currency format can also be given as a pattern
//! such as `"¤#,##0.00"`. In a pattern, `.`, `,`, `-` and `¤` are placeholders, and the decimal
//! separator, grouping separator, minus sign and currency symbol that replace them are passed along
//! in [`NumberPattern`] / [`CurrencyPattern`]. A pattern can contain only a number part and its prefix
//! and suffix, plus, for currencies, a negative pattern after `;`. The full rules are in
//! [`CurrencyPattern`].
//!
//! ```
//! use pprint_currency::{CurrencyFormat, CurrencyPattern, PatternError};
//!
//! let p = CurrencyPattern {
//!     pattern: "¤#,##0.00;(¤#,##0.00)",
//!     currency_symbol: "USD".into(),
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     minus_sign: "-".into(),
//!     min_grouping: 1,
//!     frac_digits: 2,
//! };
//! let usd = CurrencyFormat::from_pattern(p.clone())?;
//! assert_eq!(usd.format_i64(123456), "USD1,234.56");
//! assert_eq!(usd.format_i64(-123456), "(USD1,234.56)");
//!
//! // No space is added between the currency symbol and the digits;
//! // put one in the pattern or in the currency symbol if needed
//! let spaced = CurrencyFormat::from_pattern(CurrencyPattern {
//!     pattern: "¤ #,##0.00",
//!     ..p.clone()
//! })?;
//! assert_eq!(spaced.format_i64(123456), "USD 1,234.56");
//!
//! // The number of fraction digits comes from frac_digits, not from the pattern
//! let no_frac = CurrencyFormat::from_pattern(CurrencyPattern {
//!     pattern: "¤#,##0",
//!     ..p.clone()
//! })?;
//! assert_eq!(no_frac.format_i64(123456), "USD1,234.56");
//!
//! // Percent, exponent, padding and similar are not supported
//! let percent = CurrencyFormat::from_pattern(CurrencyPattern {
//!     pattern: "#,##0%",
//!     ..p
//! });
//! assert!(matches!(
//!     percent,
//!     Err(PatternError::Unexpected { ch: '%', .. })
//! ));
//! # Ok::<(), PatternError>(())
//! ```
//!
//! # Embedding in HTML templates
//!
//! With the `hypertext` feature, values can be embedded in [hypertext](https://crates.io/crates/hypertext)
//! templates. `encode_html` converts a format into one whose parts (decimal separator, grouping
//! separator, prefix and suffix and so on) are escaped for HTML. The escaping happens once, in this
//! conversion. A value paired with such a format by `with_i32` / `with_i64` (a `Formatted`) is written
//! directly into the template's buffer, without an intermediate `String`.
//!
//! ```
//! # #[cfg(feature = "hypertext")] {
//! use hypertext::prelude::*;
//! use pprint_currency::{CurrencyFormat, CurrencyParams};
//!
//! let jpy = CurrencyFormat::new(CurrencyParams {
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     grouping: 3.into(),
//!     min_grouping: 1,
//!     min_int_digits: 1,
//!     frac_digits: 0,
//!     positive_prefix: "￥".into(),
//!     positive_suffix: "".into(),
//!     negative_prefix: "-￥".into(),
//!     negative_suffix: "".into(),
//! })
//! .unwrap()
//! .encode_html();
//! let html = maud! { td { (jpy.with_i64(-1234567)) } }.render();
//! assert_eq!(html.as_inner(), "<td>-￥1,234,567</td>");
//! # }
//! ```
//!
//! Values can be written only into element content, not into attribute values.
//!
//! # Crate features
//!
//! Some combinations of grouping size, `min_grouping` and number of fraction digits are written by
//! a specialized code path, which is faster. Cargo features select which combinations get one.
//! Turning off a feature for a combination you do not use leaves its specialized code path out of
//! the build.
//!
//! A specialized code path is used only when the features for the grouping size, `min_grouping` and
//! number of fraction digits are all enabled. Other combinations are written by the generic code
//! path, which is slower. The output is the same whichever features are enabled.
//!
//! | Kind | Features | Default |
//! |---|---|---|
//! | Grouping size | `group-3` (3) / `group-indian` (3, 2) / `group-2` (2) | 3 and Indian |
//! | `min_grouping` | `min-group-1` / `min-group-2` / `min-group-3` | 1 and 2 |
//! | Fraction digits of currencies | `currency-frac-0` / `currency-frac-2` / `currency-frac-3` | 0 and 2 |
//! | Fraction digits of numbers | `number-frac` (0 to 8 digits together) | on |
//! | Writing into hypertext templates | `hypertext` | off |
//!
//! This crate is `no_std`, but requires `alloc`.

#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

#[cfg(feature = "hypertext")]
mod hypertext;
#[macro_use]
mod kernel;
mod pattern;

use alloc::borrow::Cow;
use alloc::string::String;
use core::marker::PhantomData;

pub use crate::pattern::{CurrencyPattern, NumberPattern, PatternError};

#[cfg(feature = "hypertext")]
pub use crate::hypertext::{Formatted, Html};

// README のコード例を doctest として実行する
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

use crate::kernel::{
    Fwd, GROUP2, GROUP3, INDIAN, Kernel, MIN_GROUP1, MIN_GROUP2, MIN_GROUP3, Raw, count_digits,
    grouped32, grouped64,
};

mod sealed {
    pub trait Sealed {}
}

/// The encoding of a format's parts (decimal separator, grouping separator, minus sign, prefixes
/// and suffixes).
///
/// Used as the type parameter `E` of [`NumberFormat`] / [`CurrencyFormat`]. The encodings are
/// [`Plain`], which writes the parts as they are, and `Html`, available with the `hypertext` feature,
/// whose parts are escaped for HTML. This trait cannot be implemented outside this crate.
pub trait Encoding: sealed::Sealed + core::fmt::Debug + Clone + Copy {}

/// The encoding that writes a format's parts as they are.
///
/// Formats built by `new` / `from_pattern` have this encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plain;
impl sealed::Sealed for Plain {}
impl Encoding for Plain {}

/// The error returned when a part of a format is out of range.
///
/// Returned by [`NumberFormat::new`] / [`CurrencyFormat::new`]. `from_pattern` returns it wrapped in
/// [`PatternError::Format`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatError {
    /// The number of fraction digits is greater than 19.
    FracDigitsTooLarge,
    /// `min_grouping` is 0.
    MinGroupingZero,
    /// `min_int_digits` is 0.
    MinIntDigitsZero,
    /// A group size is 0.
    GroupingZero,
    /// A group size is greater than 19.
    GroupingTooLarge,
}

impl core::fmt::Display for FormatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            FormatError::FracDigitsTooLarge => "frac_digits must be 19 or less",
            FormatError::MinGroupingZero => "min_grouping must be 1 or more",
            FormatError::MinIntDigitsZero => "min_int_digits must be 1 or more",
            FormatError::GroupingZero => "grouping width must be 1 or more",
            FormatError::GroupingTooLarge => "grouping width must be 19 or less",
        })
    }
}
impl core::error::Error for FormatError {}

/// The sizes of digit groups.
///
/// Holds the size of the rightmost group (the primary group) and the size of the groups to its left
/// (the secondary groups). Converting from a `u8` gives all groups the same size, and converting from
/// a `(u8, u8)` gives (primary, secondary) sizes.
///
/// ```
/// use pprint_currency::Grouping;
///
/// let g: Grouping = 3.into(); // 1,234,567
/// assert_eq!((g.primary(), g.secondary()), (3, 3));
/// let indian: Grouping = (3, 2).into(); // 12,34,567
/// assert_eq!((indian.primary(), indian.secondary()), (3, 2));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grouping {
    primary: u8,
    secondary: u8,
}

impl Grouping {
    /// Creates a `Grouping` from the sizes of the primary (rightmost) and secondary groups.
    ///
    /// This can be used in a `const` context. Each size must be 1 to 19. A size out of range is not
    /// rejected here but when a format is built (`new` / `from_pattern`), with
    /// [`FormatError::GroupingZero`] / [`FormatError::GroupingTooLarge`].
    ///
    /// ```
    /// use pprint_currency::Grouping;
    ///
    /// const INDIAN: Grouping = Grouping::new(3, 2);
    /// assert_eq!(INDIAN, (3, 2).into());
    /// ```
    pub const fn new(primary: u8, secondary: u8) -> Self {
        Grouping { primary, secondary }
    }

    /// Returns the size of the primary (rightmost) group.
    pub fn primary(&self) -> u8 {
        self.primary
    }

    /// Returns the size of the secondary groups.
    pub fn secondary(&self) -> u8 {
        self.secondary
    }
}

impl From<u8> for Grouping {
    fn from(n: u8) -> Self {
        Grouping {
            primary: n,
            secondary: n,
        }
    }
}

impl From<(u8, u8)> for Grouping {
    fn from((primary, secondary): (u8, u8)) -> Self {
        Grouping { primary, secondary }
    }
}

/// The parts of a number format, passed to [`NumberFormat::new`].
///
/// The string parts are [`Cow`]s, so they accept both borrowed strings such as `"-".into()` and
/// `String`s read at run time.
#[derive(Debug, Clone)]
pub struct NumberParams<'a> {
    /// The decimal separator, such as `"."` or `","`.
    pub decimal: Cow<'a, str>,
    /// The grouping separator, such as `","`, `"."` or `"\u{202f}"`.
    pub group: Cow<'a, str>,
    /// The group sizes, such as `3.into()`, or `(3, 2).into()` for Indian grouping. Each size is 1 to 19.
    pub grouping: Grouping,
    /// Groups the integer part only when it has at least this many digits plus the primary group
    /// size. At least 1.
    pub min_grouping: u8,
    /// The minimum number of integer digits. A shorter integer part is padded with leading zeros,
    /// which are grouped and counted for `min_grouping` like other digits: with 4, 5 is written as
    /// `0,005`. At least 1.
    pub min_int_digits: u8,
    /// The number of fraction digits (the scale of the value). At most 19.
    pub frac_digits: u8,
    /// The minus sign, written only before negative values.
    pub minus_sign: Cow<'a, str>,
}

/// The parts of a currency format, passed to [`CurrencyFormat::new`].
///
/// The currency symbol, any space between the symbol and the digits, and the minus sign or
/// parentheses all go in the prefixes and suffixes. Values of 0 or more get `positive_*`, and
/// negative values get `negative_*`. The string parts are [`Cow`]s, so they accept both borrowed
/// strings and `String`s.
///
/// ```
/// use pprint_currency::{CurrencyFormat, CurrencyParams};
///
/// let eur = CurrencyFormat::new(CurrencyParams {
///     decimal: ",".into(),
///     group: ".".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
///     min_int_digits: 1,
///     frac_digits: 2,
///     positive_prefix: "".into(),
///     positive_suffix: " €".into(),
///     negative_prefix: "-".into(),
///     negative_suffix: " €".into(),
/// })?;
/// assert_eq!(eur.format_i64(-123456), "-1.234,56 €");
/// assert_eq!(eur.format_i64(0), "0,00 €");
/// # Ok::<(), pprint_currency::FormatError>(())
/// ```
#[derive(Debug, Clone)]
pub struct CurrencyParams<'a> {
    /// The decimal separator.
    pub decimal: Cow<'a, str>,
    /// The grouping separator.
    pub group: Cow<'a, str>,
    /// The group sizes, such as `3.into()`, or `(3, 2).into()` for Indian grouping. Each size is 1 to 19.
    pub grouping: Grouping,
    /// Groups the integer part only when it has at least this many digits plus the primary group
    /// size. At least 1.
    pub min_grouping: u8,
    /// The minimum number of integer digits. A shorter integer part is padded with leading zeros,
    /// which are grouped and counted for `min_grouping` like other digits: with 4, 5 is written as
    /// `0,005`. At least 1.
    pub min_int_digits: u8,
    /// The number of fraction digits (the scale of the value). At most 19.
    pub frac_digits: u8,
    /// The prefix for values of 0 or more, such as `"￥"`, `"$"` or `"CHF "`.
    pub positive_prefix: Cow<'a, str>,
    /// The suffix for values of 0 or more, such as `""` or `" €"`.
    pub positive_suffix: Cow<'a, str>,
    /// The prefix for negative values, such as `"-￥"`, `"CHF-"` or `"("`.
    pub negative_prefix: Cow<'a, str>,
    /// The suffix for negative values, such as `""`, `" €"` or `")"`.
    pub negative_suffix: Cow<'a, str>,
}

/// 速い経路で扱う小数桁数の集合（ビット k が立っていれば k 桁）。features で決まる
const NUMBER_FAST_FRAC: u16 = if cfg!(feature = "number-frac") {
    0b1_1111_1111
} else {
    0
}; // 0〜8
const CURRENCY_FAST_FRAC: u16 = (cfg!(feature = "currency-frac-0") as u16)
    | (cfg!(feature = "currency-frac-2") as u16) << 2
    | (cfg!(feature = "currency-frac-3") as u16) << 3;

// 速い経路は小数 0〜8 桁だけ（dispatch_d! の腕）
const _: () = assert!(NUMBER_FAST_FRAC < 1 << 9 && CURRENCY_FAST_FRAC < 1 << 9);

/// 1 回の書き出しで増えうる最大バイト数。`sign` は符号（数値なら負符号、通貨なら前後の文字列）の最大長
fn max_len(sign: usize, group: &str, decimal: &str, min_int: u8, frac: u8) -> usize {
    // 数字は最大 20 桁（u64）＋0 の補い 1 桁か、0 で埋めた最小桁数（整数部＋小数部）。区切りは数字の数より少ない
    let digits = 21.max(min_int as usize + frac as usize);
    sign + digits + digits * group.len() + decimal.len()
}

/// 通貨の前後の文字列の長さの最大（正と負のうち長いほう）
fn affix_len(nonneg: [&str; 2], neg: [&str; 2]) -> usize {
    (nonneg[0].len() + nonneg[1].len()).max(neg[0].len() + neg[1].len())
}

/// A number format, which writes values with a grouping separator, a decimal separator and a minus
/// sign.
///
/// Built from [`NumberParams`] by [`NumberFormat::new`], or from a pattern by
/// [`NumberFormat::from_pattern`]. The parts are validated when the format is built, so writing never
/// fails. The type parameter `E` is the encoding of the parts and defaults to [`Plain`].
///
/// ```
/// use pprint_currency::{NumberFormat, NumberParams};
///
/// let f = NumberFormat::new(NumberParams {
///     decimal: ".".into(),
///     group: ",".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
///     min_int_digits: 1,
///     frac_digits: 3,
///     minus_sign: "-".into(),
/// })?;
/// assert_eq!(f.format_i64(-1234567890), "-1,234,567.890");
/// # Ok::<(), pprint_currency::FormatError>(())
/// ```
#[derive(Debug, Clone)]
pub struct NumberFormat<'a, E: Encoding = Plain> {
    decimal: Cow<'a, str>,
    group: Cow<'a, str>,
    /// 負符号（負の値の前にだけ付ける）
    minus_sign: Cow<'a, str>,
    primary: u8,
    secondary: u8,
    min_grouping: u8,
    /// 整数部の最小桁数（足りない桁は 0 で埋める）
    min_int: u8,
    frac: u8,
    /// どの書き出し方を使うか。構築時に一度だけ決める
    kernel: Kernel,
    /// 1 回の書き出しで増えうる最大バイト数（unsafe な書き込みの上限）
    max_len: usize,
    encoding: PhantomData<E>,
}

impl<'a> NumberFormat<'a> {
    /// Creates a number format from its parts.
    ///
    /// # Errors
    ///
    /// Returns an error if a part is out of range:
    ///
    /// - `frac_digits` is greater than 19: [`FormatError::FracDigitsTooLarge`]
    /// - `min_grouping` is 0: [`FormatError::MinGroupingZero`]
    /// - `min_int_digits` is 0: [`FormatError::MinIntDigitsZero`]
    /// - a size in `grouping` is 0: [`FormatError::GroupingZero`]
    /// - a size in `grouping` is greater than 19: [`FormatError::GroupingTooLarge`]
    pub fn new(p: NumberParams<'a>) -> Result<Self, FormatError> {
        if p.frac_digits > 19 {
            return Err(FormatError::FracDigitsTooLarge);
        }
        if p.min_grouping == 0 {
            return Err(FormatError::MinGroupingZero);
        }
        if p.min_int_digits == 0 {
            return Err(FormatError::MinIntDigitsZero);
        }
        let (primary, secondary) = (p.grouping.primary, p.grouping.secondary);
        if primary == 0 || secondary == 0 {
            return Err(FormatError::GroupingZero);
        }
        if primary > 19 || secondary > 19 {
            return Err(FormatError::GroupingTooLarge);
        }
        // 速い経路の条件: 小数桁数が集合に含まれ、区切り方の特殊化があり、
        // （区切るなら）minimumGroupingDigits が集合に含まれ、0 で埋めないこと
        let frac_ok = p.frac_digits <= 8
            && NUMBER_FAST_FRAC & (1 << p.frac_digits) != 0
            && p.min_int_digits == 1;
        let mg_ok = match p.min_grouping {
            1 => MIN_GROUP1,
            2 => MIN_GROUP2,
            3 => MIN_GROUP3,
            _ => false,
        };
        let kernel = match (frac_ok, primary, secondary) {
            (true, 3, 3) if GROUP3 && mg_ok => Kernel::G33,
            (true, 3, 2) if INDIAN && mg_ok => Kernel::G32,
            (true, 2, 2) if GROUP2 && mg_ok => Kernel::G22,
            _ => Kernel::Generic,
        };
        let max_len = max_len(
            p.minus_sign.len(),
            &p.group,
            &p.decimal,
            p.min_int_digits,
            p.frac_digits,
        );
        Ok(NumberFormat {
            decimal: p.decimal,
            group: p.group,
            minus_sign: p.minus_sign,
            primary,
            secondary,
            min_grouping: p.min_grouping,
            min_int: p.min_int_digits,
            frac: p.frac_digits,
            kernel,
            max_len,
            encoding: PhantomData,
        })
    }
}

impl<E: Encoding> NumberFormat<'_, E> {
    /// Returns the number of fraction digits (the scale of values).
    pub fn frac_digits(&self) -> u8 {
        self.frac
    }

    /// Appends `value`, formatted, to the end of `out`.
    ///
    /// `value` is an integer scaled by the number of fraction digits. The existing contents of `out`
    /// are kept.
    #[inline]
    pub fn write_i32(&self, out: &mut String, value: i32) {
        self.write_u32(out, value < 0, value.unsigned_abs())
    }

    /// Appends `value`, formatted, to the end of `out`.
    ///
    /// `value` is an integer scaled by the number of fraction digits. The existing contents of `out`
    /// are kept.
    ///
    /// ```
    /// use pprint_currency::{NumberFormat, NumberParams};
    ///
    /// let f = NumberFormat::new(NumberParams {
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     grouping: 3.into(),
    ///     min_grouping: 1,
    ///     min_int_digits: 1,
    ///     frac_digits: 2,
    ///     minus_sign: "-".into(),
    /// })?;
    /// let mut out = String::from("total: ");
    /// f.write_i64(&mut out, 123456);
    /// assert_eq!(out, "total: 1,234.56");
    /// # Ok::<(), pprint_currency::FormatError>(())
    /// ```
    #[inline]
    pub fn write_i64(&self, out: &mut String, value: i64) {
        self.write_u64(out, value < 0, value.unsigned_abs())
    }

    /// Returns `value`, formatted, as a new `String`.
    ///
    /// This is the same as writing into an empty `String` with [`write_i32`](Self::write_i32).
    pub fn format_i32(&self, value: i32) -> String {
        let mut s = String::new();
        self.write_i32(&mut s, value);
        s
    }

    /// Returns `value`, formatted, as a new `String`.
    ///
    /// This is the same as writing into an empty `String` with [`write_i64`](Self::write_i64).
    pub fn format_i64(&self, value: i64) -> String {
        let mut s = String::new();
        self.write_i64(&mut s, value);
        s
    }

    #[inline]
    fn write_u64(&self, out: &mut String, neg: bool, m: u64) {
        if self.kernel == Kernel::Generic {
            return self.write_generic(out, neg, m);
        }
        let (g, dec, mg) = (
            self.group.as_bytes(),
            self.decimal.as_bytes(),
            self.min_grouping as u32,
        );
        // SAFETY: 書き込むのは ASCII 数字と、&str（区切り・小数点・負符号）を丸ごとなので
        // UTF-8 は保たれる。書き込み量は構築時に計算した max_len 以内で、その分を先に reserve している
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Raw { p: start };
            if neg {
                w.s(self.minus_sign.as_bytes());
            }
            match self.kernel {
                // 定数が false の腕は選ばれないので、最適化でコードごと消える
                Kernel::G33 if GROUP3 => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped64::<3, 3, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G32 if INDIAN => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped64::<3, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G22 if GROUP2 => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped64::<2, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                // SAFETY: 構築時に、有効な特殊化のときだけ速い経路を選んでいる（Generic は先に返している）
                _ => {
                    debug_assert!(false, "無効な特殊化");
                    core::hint::unreachable_unchecked()
                }
            }
            let n = w.p.offset_from(start) as usize;
            debug_assert!(n <= self.max_len);
            v.set_len(v.len() + n);
        }
    }

    #[inline]
    fn write_u32(&self, out: &mut String, neg: bool, m: u32) {
        if self.kernel == Kernel::Generic {
            return self.write_generic(out, neg, m as u64);
        }
        let (g, dec, mg) = (
            self.group.as_bytes(),
            self.decimal.as_bytes(),
            self.min_grouping as u32,
        );
        // SAFETY: write_u64 と同じ（u32 は最大 10 桁なので max_len に収まる）
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Raw { p: start };
            if neg {
                w.s(self.minus_sign.as_bytes());
            }
            match self.kernel {
                // 定数が false の腕は選ばれないので、最適化でコードごと消える
                Kernel::G33 if GROUP3 => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped32::<3, 3, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G32 if INDIAN => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped32::<3, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G22 if GROUP2 => {
                    dispatch_d!(NUMBER_FAST_FRAC, self.frac, |D| grouped32::<2, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                // SAFETY: 構築時に、有効な特殊化のときだけ速い経路を選んでいる（Generic は先に返している）
                _ => {
                    debug_assert!(false, "無効な特殊化");
                    core::hint::unreachable_unchecked()
                }
            }
            let n = w.p.offset_from(start) as usize;
            debug_assert!(n <= self.max_len);
            v.set_len(v.len() + n);
        }
    }

    /// 速い経路に当てはまらない書式用（FBL 方式）。
    /// 比較だけで桁数を求め、branchlut と同じ分岐で上の桁から生成しながら、
    /// 1 文字ごとに残り桁数を数えて区切りと小数点を挟む。任意の幅・minimumGroupingDigits・小数 0〜19 桁に対応
    fn write_generic(&self, out: &mut String, neg: bool, m: u64) {
        let d = self.frac as u32;
        let n = count_digits(m);
        let total = n.max(d + self.min_int as u32); // 整数部が最小桁数に足りなければ先頭に 0 を補う
        let int_len = total - d;
        let (p, sc) = (self.primary as u32, self.secondary as u32);
        let grouping = p > 0 && int_len >= p + self.min_grouping as u32;
        // 先頭グループの桁数（区切らないときは整数部全体）
        let first = if grouping {
            let h = int_len - p;
            match h % sc {
                0 => sc,
                r => r,
            }
        } else {
            int_len
        };
        // SAFETY: 速い経路と同じ。書き込むのは ASCII 数字と &str を丸ごとで、量は max_len 以内
        // （数字は 20 桁か、最小桁数＋小数桁数のうち多いほうまで。区切りはそれより少ない）。その分を先に reserve している
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Fwd {
                w: Raw { p: start },
                int_left: int_len,
                grp_left: first,
                primary: p,
                secondary: sc,
                has_frac: d > 0,
                group: self.group.as_bytes(),
                decimal: self.decimal.as_bytes(),
            };
            if neg {
                w.w.s(self.minus_sign.as_bytes());
            }
            for _ in n..total {
                w.digit(b'0');
            }
            w.u64(m);
            let written = w.w.p.offset_from(start) as usize;
            debug_assert!(written <= self.max_len);
            v.set_len(v.len() + written);
        }
    }
}

/// A currency format, which writes values with a grouping separator, a decimal separator and a
/// prefix and suffix (such as a currency symbol).
///
/// Built from [`CurrencyParams`] by [`CurrencyFormat::new`], or from a pattern by
/// [`CurrencyFormat::from_pattern`]. The parts are validated when the format is built, so writing
/// never fails. The type parameter `E` is the encoding of the parts and defaults to [`Plain`].
///
/// ```
/// use pprint_currency::{CurrencyFormat, CurrencyParams};
///
/// let usd = CurrencyFormat::new(CurrencyParams {
///     decimal: ".".into(),
///     group: ",".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
///     min_int_digits: 1,
///     frac_digits: 2,
///     positive_prefix: "$".into(),
///     positive_suffix: "".into(),
///     negative_prefix: "($".into(),
///     negative_suffix: ")".into(),
/// })?;
/// assert_eq!(usd.format_i64(123456), "$1,234.56");
/// assert_eq!(usd.format_i64(-123456), "($1,234.56)");
/// # Ok::<(), pprint_currency::FormatError>(())
/// ```
#[derive(Debug, Clone)]
pub struct CurrencyFormat<'a, E: Encoding = Plain> {
    decimal: Cow<'a, str>,
    group: Cow<'a, str>,
    /// 非負の値の [前, 後]
    nonneg_affix: [Cow<'a, str>; 2],
    /// 負の値の [前, 後]
    neg_affix: [Cow<'a, str>; 2],
    primary: u8,
    secondary: u8,
    min_grouping: u8,
    /// 整数部の最小桁数（足りない桁は 0 で埋める）
    min_int: u8,
    frac: u8,
    /// どの書き出し方を使うか。構築時に一度だけ決める
    kernel: Kernel,
    /// 1 回の書き出しで増えうる最大バイト数（unsafe な書き込みの上限）
    max_len: usize,
    encoding: PhantomData<E>,
}

impl<'a> CurrencyFormat<'a> {
    /// Creates a currency format from its parts.
    ///
    /// # Errors
    ///
    /// Returns an error if a part is out of range:
    ///
    /// - `frac_digits` is greater than 19: [`FormatError::FracDigitsTooLarge`]
    /// - `min_grouping` is 0: [`FormatError::MinGroupingZero`]
    /// - `min_int_digits` is 0: [`FormatError::MinIntDigitsZero`]
    /// - a size in `grouping` is 0: [`FormatError::GroupingZero`]
    /// - a size in `grouping` is greater than 19: [`FormatError::GroupingTooLarge`]
    pub fn new(p: CurrencyParams<'a>) -> Result<Self, FormatError> {
        if p.frac_digits > 19 {
            return Err(FormatError::FracDigitsTooLarge);
        }
        if p.min_grouping == 0 {
            return Err(FormatError::MinGroupingZero);
        }
        if p.min_int_digits == 0 {
            return Err(FormatError::MinIntDigitsZero);
        }
        let (primary, secondary) = (p.grouping.primary, p.grouping.secondary);
        if primary == 0 || secondary == 0 {
            return Err(FormatError::GroupingZero);
        }
        if primary > 19 || secondary > 19 {
            return Err(FormatError::GroupingTooLarge);
        }
        // 速い経路の条件: 小数桁数が集合に含まれ、区切り方の特殊化があり、
        // （区切るなら）minimumGroupingDigits が集合に含まれ、0 で埋めないこと
        let frac_ok = p.frac_digits <= 8
            && CURRENCY_FAST_FRAC & (1 << p.frac_digits) != 0
            && p.min_int_digits == 1;
        let mg_ok = match p.min_grouping {
            1 => MIN_GROUP1,
            2 => MIN_GROUP2,
            3 => MIN_GROUP3,
            _ => false,
        };
        let kernel = match (frac_ok, primary, secondary) {
            (true, 3, 3) if GROUP3 && mg_ok => Kernel::G33,
            (true, 3, 2) if INDIAN && mg_ok => Kernel::G32,
            (true, 2, 2) if GROUP2 && mg_ok => Kernel::G22,
            _ => Kernel::Generic,
        };
        let max_len = max_len(
            affix_len(
                [&p.positive_prefix, &p.positive_suffix],
                [&p.negative_prefix, &p.negative_suffix],
            ),
            &p.group,
            &p.decimal,
            p.min_int_digits,
            p.frac_digits,
        );
        Ok(CurrencyFormat {
            decimal: p.decimal,
            group: p.group,
            nonneg_affix: [p.positive_prefix, p.positive_suffix],
            neg_affix: [p.negative_prefix, p.negative_suffix],
            primary,
            secondary,
            min_grouping: p.min_grouping,
            min_int: p.min_int_digits,
            frac: p.frac_digits,
            kernel,
            max_len,
            encoding: PhantomData,
        })
    }
}

impl<E: Encoding> CurrencyFormat<'_, E> {
    /// Returns the number of fraction digits (the scale of values).
    pub fn frac_digits(&self) -> u8 {
        self.frac
    }

    /// Appends `value`, formatted, to the end of `out`.
    ///
    /// `value` is an integer scaled by the number of fraction digits. The existing contents of `out`
    /// are kept.
    #[inline]
    pub fn write_i32(&self, out: &mut String, value: i32) {
        self.write_u32(out, value < 0, value.unsigned_abs())
    }

    /// Appends `value`, formatted, to the end of `out`.
    ///
    /// `value` is an integer scaled by the number of fraction digits. The existing contents of `out`
    /// are kept.
    ///
    /// ```
    /// use pprint_currency::{CurrencyFormat, CurrencyParams};
    ///
    /// let f = CurrencyFormat::new(CurrencyParams {
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     grouping: 3.into(),
    ///     min_grouping: 1,
    ///     min_int_digits: 1,
    ///     frac_digits: 2,
    ///     positive_prefix: "".into(),
    ///     positive_suffix: " USD".into(),
    ///     negative_prefix: "-".into(),
    ///     negative_suffix: " USD".into(),
    /// })?;
    /// let mut out = String::from("total: ");
    /// f.write_i64(&mut out, 123456);
    /// assert_eq!(out, "total: 1,234.56 USD");
    /// # Ok::<(), pprint_currency::FormatError>(())
    /// ```
    #[inline]
    pub fn write_i64(&self, out: &mut String, value: i64) {
        self.write_u64(out, value < 0, value.unsigned_abs())
    }

    /// Returns `value`, formatted, as a new `String`.
    ///
    /// This is the same as writing into an empty `String` with [`write_i32`](Self::write_i32).
    pub fn format_i32(&self, value: i32) -> String {
        let mut s = String::new();
        self.write_i32(&mut s, value);
        s
    }

    /// Returns `value`, formatted, as a new `String`.
    ///
    /// This is the same as writing into an empty `String` with [`write_i64`](Self::write_i64).
    pub fn format_i64(&self, value: i64) -> String {
        let mut s = String::new();
        self.write_i64(&mut s, value);
        s
    }

    #[inline]
    fn write_u64(&self, out: &mut String, neg: bool, m: u64) {
        if self.kernel == Kernel::Generic {
            return self.write_generic(out, neg, m);
        }
        let affix = if neg {
            &self.neg_affix
        } else {
            &self.nonneg_affix
        };
        let (g, dec, mg) = (
            self.group.as_bytes(),
            self.decimal.as_bytes(),
            self.min_grouping as u32,
        );
        // SAFETY: 書き込むのは ASCII 数字と、&str（区切り・小数点・前後の文字列）を丸ごとなので
        // UTF-8 は保たれる。書き込み量は構築時に計算した max_len 以内で、その分を先に reserve している
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Raw { p: start };
            w.s(affix[0].as_bytes());
            match self.kernel {
                // 定数が false の腕は選ばれないので、最適化でコードごと消える
                Kernel::G33 if GROUP3 => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped64::<3, 3, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G32 if INDIAN => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped64::<3, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G22 if GROUP2 => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped64::<2, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                // SAFETY: 構築時に、有効な特殊化のときだけ速い経路を選んでいる（Generic は先に返している）
                _ => {
                    debug_assert!(false, "無効な特殊化");
                    core::hint::unreachable_unchecked()
                }
            }
            w.s(affix[1].as_bytes());
            let n = w.p.offset_from(start) as usize;
            debug_assert!(n <= self.max_len);
            v.set_len(v.len() + n);
        }
    }

    #[inline]
    fn write_u32(&self, out: &mut String, neg: bool, m: u32) {
        if self.kernel == Kernel::Generic {
            return self.write_generic(out, neg, m as u64);
        }
        let affix = if neg {
            &self.neg_affix
        } else {
            &self.nonneg_affix
        };
        let (g, dec, mg) = (
            self.group.as_bytes(),
            self.decimal.as_bytes(),
            self.min_grouping as u32,
        );
        // SAFETY: write_u64 と同じ（u32 は最大 10 桁なので max_len に収まる）
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Raw { p: start };
            w.s(affix[0].as_bytes());
            match self.kernel {
                // 定数が false の腕は選ばれないので、最適化でコードごと消える
                Kernel::G33 if GROUP3 => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped32::<3, 3, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G32 if INDIAN => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped32::<3, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                Kernel::G22 if GROUP2 => {
                    dispatch_d!(CURRENCY_FAST_FRAC, self.frac, |D| grouped32::<2, 2, D>(
                        &mut w, m, mg, g, dec
                    ))
                }
                // SAFETY: 構築時に、有効な特殊化のときだけ速い経路を選んでいる（Generic は先に返している）
                _ => {
                    debug_assert!(false, "無効な特殊化");
                    core::hint::unreachable_unchecked()
                }
            }
            w.s(affix[1].as_bytes());
            let n = w.p.offset_from(start) as usize;
            debug_assert!(n <= self.max_len);
            v.set_len(v.len() + n);
        }
    }

    /// 速い経路に当てはまらない書式用（FBL 方式）。
    /// 比較だけで桁数を求め、branchlut と同じ分岐で上の桁から生成しながら、
    /// 1 文字ごとに残り桁数を数えて区切りと小数点を挟む。任意の幅・minimumGroupingDigits・小数 0〜19 桁に対応
    fn write_generic(&self, out: &mut String, neg: bool, m: u64) {
        let d = self.frac as u32;
        let n = count_digits(m);
        let total = n.max(d + self.min_int as u32); // 整数部が最小桁数に足りなければ先頭に 0 を補う
        let int_len = total - d;
        let (p, sc) = (self.primary as u32, self.secondary as u32);
        let grouping = p > 0 && int_len >= p + self.min_grouping as u32;
        // 先頭グループの桁数（区切らないときは整数部全体）
        let first = if grouping {
            let h = int_len - p;
            match h % sc {
                0 => sc,
                r => r,
            }
        } else {
            int_len
        };
        let affix = if neg {
            &self.neg_affix
        } else {
            &self.nonneg_affix
        };
        // SAFETY: 速い経路と同じ。書き込むのは ASCII 数字と &str を丸ごとで、量は max_len 以内
        // （数字は 20 桁か、最小桁数＋小数桁数のうち多いほうまで。区切りはそれより少ない）。その分を先に reserve している
        unsafe {
            let v = out.as_mut_vec();
            v.reserve(self.max_len);
            let start = v.as_mut_ptr().add(v.len());
            let mut w = Fwd {
                w: Raw { p: start },
                int_left: int_len,
                grp_left: first,
                primary: p,
                secondary: sc,
                has_frac: d > 0,
                group: self.group.as_bytes(),
                decimal: self.decimal.as_bytes(),
            };
            w.w.s(affix[0].as_bytes());
            for _ in n..total {
                w.digit(b'0');
            }
            w.u64(m);
            w.w.s(affix[1].as_bytes());
            let written = w.w.p.offset_from(start) as usize;
            debug_assert!(written <= self.max_len);
            v.set_len(v.len() + written);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::Kernel;

    /// 有効な features から期待される書き出し方
    #[allow(clippy::match_like_matches_macro)]
    fn expected(p: u8, s: u8, mg: u8, mi: u8, d: u8, mask: u16) -> Kernel {
        let frac_ok = d <= 8 && mask & (1 << d) != 0 && mi == 1;
        let mg_ok = match mg {
            1 => cfg!(feature = "min-group-1"),
            2 => cfg!(feature = "min-group-2"),
            3 => cfg!(feature = "min-group-3"),
            _ => false,
        };
        match (p, s) {
            _ if !frac_ok => Kernel::Generic,
            (3, 3) if cfg!(feature = "group-3") && mg_ok => Kernel::G33,
            (3, 2) if cfg!(feature = "group-indian") && mg_ok => Kernel::G32,
            (2, 2) if cfg!(feature = "group-2") && mg_ok => Kernel::G22,
            _ => Kernel::Generic,
        }
    }

    #[test]
    fn fast_path_selection() {
        for (p, s) in [(3, 3), (3, 2), (2, 2), (2, 3), (4, 4), (1, 1), (3, 4)] {
            for (mg, mi) in (1..=4).flat_map(|mg| [(mg, 1), (mg, 2), (mg, 4)]) {
                for d in 0..=19 {
                    let cur = CurrencyFormat::new(CurrencyParams {
                        decimal: ".".into(),
                        group: ",".into(),
                        grouping: (p, s).into(),
                        min_grouping: mg,
                        min_int_digits: mi,
                        frac_digits: d,
                        positive_prefix: "".into(),
                        positive_suffix: "".into(),
                        negative_prefix: "-".into(),
                        negative_suffix: "".into(),
                    })
                    .unwrap();
                    assert_eq!(
                        cur.kernel,
                        expected(p, s, mg, mi, d, CURRENCY_FAST_FRAC),
                        "currency {p},{s} mg={mg} mi={mi} d={d}"
                    );
                    let num = NumberFormat::new(NumberParams {
                        decimal: ".".into(),
                        group: ",".into(),
                        grouping: (p, s).into(),
                        min_grouping: mg,
                        min_int_digits: mi,
                        frac_digits: d,
                        minus_sign: "-".into(),
                    })
                    .unwrap();
                    assert_eq!(
                        num.kernel,
                        expected(p, s, mg, mi, d, NUMBER_FAST_FRAC),
                        "number {p},{s} mg={mg} mi={mi} d={d}"
                    );
                }
            }
        }
    }
}
