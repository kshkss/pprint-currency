//! 整数型で表した固定小数点数を、ロケールの書式（区切り・小数点・記号）で文字列にする。
//!
//! 書式には、数値用の [`NumberFormat`] と通貨用の [`CurrencyFormat`] がある。数値の書式は小数点・桁区切り・
//! 負符号で決まり、通貨の書式はそれに加えて、正の値と負の値それぞれの前後に付ける文字列（通貨記号や括弧など）で決まる。
//! 書式は、部品を直接指定する [`NumberParams`] / [`CurrencyParams`] からも、書式文字列と記号を指定する
//! [`NumberPattern`] / [`CurrencyPattern`] からも作れる。値の検証は書式を作るときに済むので、
//! 書き出すときにエラーは起きない。
//!
//! ```
//! use pprint_currency::{CurrencyFormat, CurrencyParams};
//!
//! let jpy = CurrencyFormat::new(CurrencyParams {
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     grouping: 3.into(),
//!     min_grouping: 1,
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
//! # 値の表し方
//!
//! 値は、小数桁数（`frac_digits`）をスケールとする整数（`i32` / `i64`）で渡す。数字は ASCII（`0`〜`9`）で書き出す。
//!
//! ```
//! use pprint_currency::{FormatError, NumberFormat, NumberParams};
//!
//! let de = NumberParams {
//!     decimal: ",".into(),
//!     group: ".".into(),
//!     grouping: 3.into(),
//!     min_grouping: 1,
//!     frac_digits: 2,
//!     minus_sign: "-".into(),
//! };
//! let f = NumberFormat::new(de.clone())?;
//! // 小数 2 桁なので、1234.56 は 123456、0.05 は 5 で渡す
//! assert_eq!(f.format_i64(123456), "1.234,56");
//! assert_eq!(f.format_i32(5), "0,05");
//!
//! // 小数桁数は 19 まで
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
//! # 桁区切り
//!
//! 桁区切りの幅は [`Grouping`] で指定する。3 桁区切りのほかに、インド式のように右端のグループと
//! それより左のグループで幅を変えることもできる。`min_grouping` を使うと、整数部の桁数が少ないときは
//! 区切らないようにできる。
//!
//! ```
//! use pprint_currency::{FormatError, NumberFormat, NumberParams};
//!
//! let p = NumberParams {
//!     decimal: ".".into(),
//!     group: ",".into(),
//!     grouping: (3, 2).into(),
//!     min_grouping: 1,
//!     frac_digits: 0,
//!     minus_sign: "-".into(),
//! };
//! assert_eq!(
//!     NumberFormat::new(p.clone())?.format_i64(1234567),
//!     "12,34,567"
//! );
//!
//! // 整数部が min_grouping＋右端のグループの幅（2＋3 = 5）桁以上のときだけ区切る
//! let mg2 = NumberFormat::new(NumberParams {
//!     grouping: 3.into(),
//!     min_grouping: 2,
//!     ..p.clone()
//! })?;
//! assert_eq!(mg2.format_i64(1234), "1234");
//! assert_eq!(mg2.format_i64(12345), "12,345");
//!
//! // グループ幅は 1〜19、min_grouping は 1 以上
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
//! # 書式文字列から作る
//!
//! 区切りの幅と通貨の前後の文字列は、書式文字列（例: `"¤#,##0.00"`）でも指定できる。書式文字列の中の
//! `.`・`,`・`-`・`¤` はプレースホルダで、そこに入れる小数点・桁区切り・負符号・通貨記号は
//! [`NumberPattern`] / [`CurrencyPattern`] で一緒に渡す。書けるのは数値部と前後の文字、
//! 通貨では負の数の書式（`;` 以降）だけ。書式文字列の詳しい規則は [`CurrencyPattern`] にある。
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
//! // 通貨記号と数字の間に空白は自動では入らない。空白が要るときは書式文字列か通貨記号に含める
//! let spaced = CurrencyFormat::from_pattern(CurrencyPattern {
//!     pattern: "¤ #,##0.00",
//!     ..p.clone()
//! })?;
//! assert_eq!(spaced.format_i64(123456), "USD 1,234.56");
//!
//! // 小数桁数は書式文字列ではなく frac_digits で決まる
//! let no_frac = CurrencyFormat::from_pattern(CurrencyPattern {
//!     pattern: "¤#,##0",
//!     ..p.clone()
//! })?;
//! assert_eq!(no_frac.format_i64(123456), "USD1,234.56");
//!
//! // パーセント・指数・パディングなどは書けない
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
//! # HTML テンプレートに埋め込む
//!
//! feature `hypertext` を有効にすると、[hypertext](https://crates.io/crates/hypertext) のテンプレートに
//! 値を埋め込める。書式を `encode_html` で変換すると、部品（小数点・桁区切り・前後の文字列など）を
//! HTML 用にエスケープした書式になる。エスケープはこの変換のときに一度だけ行う。`with_i32` / `with_i64` で
//! 値と組にしたもの（`Formatted`）はテンプレートのバッファへ直接書き出すので、中間の `String` を作らない。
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
//! 書き出せるのは要素の本文だけで、属性値には使えない。
//!
//! # Crate features
//!
//! 区切りの幅・`min_grouping`・小数桁数の組み合わせによっては、専用の処理で速く書き出す。
//! どの組み合わせに専用の処理を入れるかは、features で選べる。使わない組み合わせの feature を切ると、
//! その専用の処理はコードに含まれない。
//!
//! 専用の処理を使うのは、区切りの幅・`min_grouping`・小数桁数の feature がすべて有効なときだけ。
//! それ以外の組み合わせは、汎用の処理で書き出すので遅くなる。どの features を選んでも出力は同じ。
//!
//! | 種類 | feature | 既定 |
//! |---|---|---|
//! | 区切り方 | `group-3`（3 桁）/ `group-indian`（3, 2）/ `group-2`（2 桁） | 3 桁・インド式 |
//! | `min_grouping` | `min-group-1` / `min-group-2` / `min-group-3` | 1・2 |
//! | 通貨の小数桁数 | `currency-frac-0` / `currency-frac-2` / `currency-frac-3` | 0・2 |
//! | 数値の小数桁数 | `number-frac`（0〜8 桁をまとめて） | オン |
//! | hypertext のテンプレートへの書き出し | `hypertext` | オフ |
//!
//! `no_std` の環境でも使える。ただし `alloc` が必要。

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

use crate::kernel::{
    Fwd, GROUP2, GROUP3, INDIAN, Kernel, MIN_GROUP1, MIN_GROUP2, MIN_GROUP3, Raw, count_digits,
    grouped32, grouped64,
};

mod sealed {
    pub trait Sealed {}
}

/// 書式の部品（小数点・桁区切り・負符号・前後の文字列）の符号化を表す型。
///
/// [`NumberFormat`] / [`CurrencyFormat`] の型引数 `E` に使う。部品をそのまま書き出す [`Plain`] と、
/// feature `hypertext` で使える、HTML 用にエスケープ済みの `Html` がある。
/// このトレイトはこのクレートの外では実装できない。
pub trait Encoding: sealed::Sealed + core::fmt::Debug + Clone + Copy {}

/// 部品をそのまま書き出す符号化。
///
/// `new` / `from_pattern` で作った書式は、この符号化になる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Plain;
impl sealed::Sealed for Plain {}
impl Encoding for Plain {}

/// 書式の値が範囲外のときのエラー。
///
/// [`NumberFormat::new`] / [`CurrencyFormat::new`] が返す。`from_pattern` では
/// [`PatternError::Format`] に入って返る。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatError {
    /// 小数桁数が 19 を超えている
    FracDigitsTooLarge,
    /// minimumGroupingDigits が 0
    MinGroupingZero,
    /// グループ幅が 0
    GroupingZero,
    /// グループ幅が 19 を超えている
    GroupingTooLarge,
}

impl core::fmt::Display for FormatError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            FormatError::FracDigitsTooLarge => "frac_digits must be 19 or less",
            FormatError::MinGroupingZero => "min_grouping must be 1 or more",
            FormatError::GroupingZero => "grouping width must be 1 or more",
            FormatError::GroupingTooLarge => "grouping width must be 19 or less",
        })
    }
}
impl core::error::Error for FormatError {}

/// 桁区切りのグループの幅。
///
/// 右端のグループ（第1グループ）と、それより左のグループ（第2グループ以降）の幅を持つ。
/// `u8` から作ると全グループが同じ幅になり、`(u8, u8)` から作ると（第1グループ, 第2グループ以降）の幅になる。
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
    /// 第1グループ（右端）と第2グループ以降の幅から作る。
    ///
    /// `const` の中でも使える。各幅は 1〜19 で、範囲外の幅はここではなく、書式を作るとき（`new` / `from_pattern`）に
    /// [`FormatError::GroupingZero`] / [`FormatError::GroupingTooLarge`] になる。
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

    /// 第1グループ（右端）の幅を返す。
    pub fn primary(&self) -> u8 {
        self.primary
    }

    /// 第2グループ以降の幅を返す。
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

/// 数値の書式の部品。[`NumberFormat::new`] に渡す。
///
/// 文字列の部品は [`Cow`] なので、`"-".into()` のような借用の文字列も、実行時に読み込んだ `String` も渡せる。
#[derive(Debug, Clone)]
pub struct NumberParams<'a> {
    /// 小数点（例: `"."`、`","`）。
    pub decimal: Cow<'a, str>,
    /// 桁区切り（例: `","`、`"."`、`"\u{202f}"`）。
    pub group: Cow<'a, str>,
    /// グループの幅（例: `3.into()`、インド式なら `(3, 2).into()`）。各幅は 1〜19。
    pub grouping: Grouping,
    /// 整数部がこの桁数＋第1グループの幅以上のときだけ区切る。1 以上。
    pub min_grouping: u8,
    /// 小数桁数（値のスケール）。19 以下。
    pub frac_digits: u8,
    /// 負符号。負の値の前にだけ付ける。
    pub minus_sign: Cow<'a, str>,
}

/// 通貨の書式の部品。[`CurrencyFormat::new`] に渡す。
///
/// 通貨記号、記号と数字の間の空白、負符号や括弧は、前後の文字列に含める。値が 0 以上なら `positive_*` が、
/// 負なら `negative_*` が付く。文字列の部品は [`Cow`] なので、借用の文字列も `String` も渡せる。
///
/// ```
/// use pprint_currency::{CurrencyFormat, CurrencyParams};
///
/// let eur = CurrencyFormat::new(CurrencyParams {
///     decimal: ",".into(),
///     group: ".".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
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
    /// 小数点。
    pub decimal: Cow<'a, str>,
    /// 桁区切り。
    pub group: Cow<'a, str>,
    /// グループの幅（例: `3.into()`、インド式なら `(3, 2).into()`）。各幅は 1〜19。
    pub grouping: Grouping,
    /// 整数部がこの桁数＋第1グループの幅以上のときだけ区切る。1 以上。
    pub min_grouping: u8,
    /// 小数桁数（値のスケール）。19 以下。
    pub frac_digits: u8,
    /// 0 以上の値の前に付ける文字列（例: `"￥"`、`"$"`、`"CHF "`）。
    pub positive_prefix: Cow<'a, str>,
    /// 0 以上の値の後に付ける文字列（例: `""`、`" €"`）。
    pub positive_suffix: Cow<'a, str>,
    /// 負の値の前に付ける文字列（例: `"-￥"`、`"CHF-"`、`"("`）。
    pub negative_prefix: Cow<'a, str>,
    /// 負の値の後に付ける文字列（例: `""`、`" €"`、`")"`）。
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
fn max_len(sign: usize, group: &str, decimal: &str) -> usize {
    // 数字は最大 20 桁（u64）＋0 の補い 1 桁。区切りは数字の数より少ない
    sign + 21 + 20 * group.len() + decimal.len()
}

/// 通貨の前後の文字列の長さの最大（正と負のうち長いほう）
fn affix_len(nonneg: [&str; 2], neg: [&str; 2]) -> usize {
    (nonneg[0].len() + nonneg[1].len()).max(neg[0].len() + neg[1].len())
}

/// 数値の書式。値を、桁区切り・小数点・負符号の付いた文字列に書き出す。
///
/// [`NumberFormat::new`] で [`NumberParams`] から、または [`NumberFormat::from_pattern`] で書式文字列から作る。
/// 値の検証は作るときに済んでいるので、書き出しは失敗しない。
/// 型引数 `E` は部品の符号化で、既定は [`Plain`]。
///
/// ```
/// use pprint_currency::{NumberFormat, NumberParams};
///
/// let f = NumberFormat::new(NumberParams {
///     decimal: ".".into(),
///     group: ",".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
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
    frac: u8,
    /// どの書き出し方を使うか。構築時に一度だけ決める
    kernel: Kernel,
    /// 1 回の書き出しで増えうる最大バイト数（unsafe な書き込みの上限）
    max_len: usize,
    encoding: PhantomData<E>,
}

impl<'a> NumberFormat<'a> {
    /// 部品から数値の書式を作る。
    ///
    /// # Errors
    ///
    /// 値が範囲外なら [`FormatError`] を返す。
    ///
    /// - `frac_digits` が 19 を超える: [`FormatError::FracDigitsTooLarge`]
    /// - `min_grouping` が 0: [`FormatError::MinGroupingZero`]
    /// - `grouping` の幅に 0 がある: [`FormatError::GroupingZero`]
    /// - `grouping` の幅に 19 を超えるものがある: [`FormatError::GroupingTooLarge`]
    pub fn new(p: NumberParams<'a>) -> Result<Self, FormatError> {
        if p.frac_digits > 19 {
            return Err(FormatError::FracDigitsTooLarge);
        }
        if p.min_grouping == 0 {
            return Err(FormatError::MinGroupingZero);
        }
        let (primary, secondary) = (p.grouping.primary, p.grouping.secondary);
        if primary == 0 || secondary == 0 {
            return Err(FormatError::GroupingZero);
        }
        if primary > 19 || secondary > 19 {
            return Err(FormatError::GroupingTooLarge);
        }
        // 速い経路の条件: 小数桁数が集合に含まれ、区切り方の特殊化があり、
        // （区切るなら）minimumGroupingDigits が集合に含まれること
        let frac_ok = p.frac_digits <= 8 && NUMBER_FAST_FRAC & (1 << p.frac_digits) != 0;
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
        let max_len = max_len(p.minus_sign.len(), &p.group, &p.decimal);
        Ok(NumberFormat {
            decimal: p.decimal,
            group: p.group,
            minus_sign: p.minus_sign,
            primary,
            secondary,
            min_grouping: p.min_grouping,
            frac: p.frac_digits,
            kernel,
            max_len,
            encoding: PhantomData,
        })
    }
}

impl<E: Encoding> NumberFormat<'_, E> {
    /// 小数桁数（値のスケール）を返す。
    pub fn frac_digits(&self) -> u8 {
        self.frac
    }

    /// `value` を書式どおりに `out` の末尾に追記する。
    ///
    /// `value` は、小数桁数をスケールとする整数。`out` にもとからある内容は残る。
    #[inline]
    pub fn write_i32(&self, out: &mut String, value: i32) {
        self.write_u32(out, value < 0, value.unsigned_abs())
    }

    /// `value` を書式どおりに `out` の末尾に追記する。
    ///
    /// `value` は、小数桁数をスケールとする整数。`out` にもとからある内容は残る。
    ///
    /// ```
    /// use pprint_currency::{NumberFormat, NumberParams};
    ///
    /// let f = NumberFormat::new(NumberParams {
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     grouping: 3.into(),
    ///     min_grouping: 1,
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

    /// `value` を書式どおりに書き出した、新しい `String` を返す。
    ///
    /// [`write_i32`](Self::write_i32) で空の `String` に書き出すのと同じ。
    pub fn format_i32(&self, value: i32) -> String {
        let mut s = String::new();
        self.write_i32(&mut s, value);
        s
    }

    /// `value` を書式どおりに書き出した、新しい `String` を返す。
    ///
    /// [`write_i64`](Self::write_i64) で空の `String` に書き出すのと同じ。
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
        let total = n.max(d + 1); // 0.05 のような値は先頭に 0 を補う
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
        // （数字は最大 20 桁、区切りはそれより少ない）。その分を先に reserve している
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

/// 通貨の書式。値を、桁区切り・小数点と前後の文字列（通貨記号など）の付いた文字列に書き出す。
///
/// [`CurrencyFormat::new`] で [`CurrencyParams`] から、または [`CurrencyFormat::from_pattern`] で書式文字列から作る。
/// 値の検証は作るときに済んでいるので、書き出しは失敗しない。
/// 型引数 `E` は部品の符号化で、既定は [`Plain`]。
///
/// ```
/// use pprint_currency::{CurrencyFormat, CurrencyParams};
///
/// let usd = CurrencyFormat::new(CurrencyParams {
///     decimal: ".".into(),
///     group: ",".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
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
    frac: u8,
    /// どの書き出し方を使うか。構築時に一度だけ決める
    kernel: Kernel,
    /// 1 回の書き出しで増えうる最大バイト数（unsafe な書き込みの上限）
    max_len: usize,
    encoding: PhantomData<E>,
}

impl<'a> CurrencyFormat<'a> {
    /// 部品から通貨の書式を作る。
    ///
    /// # Errors
    ///
    /// 値が範囲外なら [`FormatError`] を返す。
    ///
    /// - `frac_digits` が 19 を超える: [`FormatError::FracDigitsTooLarge`]
    /// - `min_grouping` が 0: [`FormatError::MinGroupingZero`]
    /// - `grouping` の幅に 0 がある: [`FormatError::GroupingZero`]
    /// - `grouping` の幅に 19 を超えるものがある: [`FormatError::GroupingTooLarge`]
    pub fn new(p: CurrencyParams<'a>) -> Result<Self, FormatError> {
        if p.frac_digits > 19 {
            return Err(FormatError::FracDigitsTooLarge);
        }
        if p.min_grouping == 0 {
            return Err(FormatError::MinGroupingZero);
        }
        let (primary, secondary) = (p.grouping.primary, p.grouping.secondary);
        if primary == 0 || secondary == 0 {
            return Err(FormatError::GroupingZero);
        }
        if primary > 19 || secondary > 19 {
            return Err(FormatError::GroupingTooLarge);
        }
        // 速い経路の条件: 小数桁数が集合に含まれ、区切り方の特殊化があり、
        // （区切るなら）minimumGroupingDigits が集合に含まれること
        let frac_ok = p.frac_digits <= 8 && CURRENCY_FAST_FRAC & (1 << p.frac_digits) != 0;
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
        );
        Ok(CurrencyFormat {
            decimal: p.decimal,
            group: p.group,
            nonneg_affix: [p.positive_prefix, p.positive_suffix],
            neg_affix: [p.negative_prefix, p.negative_suffix],
            primary,
            secondary,
            min_grouping: p.min_grouping,
            frac: p.frac_digits,
            kernel,
            max_len,
            encoding: PhantomData,
        })
    }
}

impl<E: Encoding> CurrencyFormat<'_, E> {
    /// 小数桁数（値のスケール）を返す。
    pub fn frac_digits(&self) -> u8 {
        self.frac
    }

    /// `value` を書式どおりに `out` の末尾に追記する。
    ///
    /// `value` は、小数桁数をスケールとする整数。`out` にもとからある内容は残る。
    #[inline]
    pub fn write_i32(&self, out: &mut String, value: i32) {
        self.write_u32(out, value < 0, value.unsigned_abs())
    }

    /// `value` を書式どおりに `out` の末尾に追記する。
    ///
    /// `value` は、小数桁数をスケールとする整数。`out` にもとからある内容は残る。
    ///
    /// ```
    /// use pprint_currency::{CurrencyFormat, CurrencyParams};
    ///
    /// let f = CurrencyFormat::new(CurrencyParams {
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     grouping: 3.into(),
    ///     min_grouping: 1,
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

    /// `value` を書式どおりに書き出した、新しい `String` を返す。
    ///
    /// [`write_i32`](Self::write_i32) で空の `String` に書き出すのと同じ。
    pub fn format_i32(&self, value: i32) -> String {
        let mut s = String::new();
        self.write_i32(&mut s, value);
        s
    }

    /// `value` を書式どおりに書き出した、新しい `String` を返す。
    ///
    /// [`write_i64`](Self::write_i64) で空の `String` に書き出すのと同じ。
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
        let total = n.max(d + 1); // 0.05 のような値は先頭に 0 を補う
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
        // （数字は最大 20 桁、区切りはそれより少ない）。その分を先に reserve している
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
    fn expected(p: u8, s: u8, mg: u8, d: u8, mask: u16) -> Kernel {
        let frac_ok = d <= 8 && mask & (1 << d) != 0;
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
            for mg in 1..=4 {
                for d in 0..=19 {
                    let cur = CurrencyFormat::new(CurrencyParams {
                        decimal: ".".into(),
                        group: ",".into(),
                        grouping: (p, s).into(),
                        min_grouping: mg,
                        frac_digits: d,
                        positive_prefix: "".into(),
                        positive_suffix: "".into(),
                        negative_prefix: "-".into(),
                        negative_suffix: "".into(),
                    })
                    .unwrap();
                    assert_eq!(
                        cur.kernel,
                        expected(p, s, mg, d, CURRENCY_FAST_FRAC),
                        "currency {p},{s} mg={mg} d={d}"
                    );
                    let num = NumberFormat::new(NumberParams {
                        decimal: ".".into(),
                        group: ",".into(),
                        grouping: (p, s).into(),
                        min_grouping: mg,
                        frac_digits: d,
                        minus_sign: "-".into(),
                    })
                    .unwrap();
                    assert_eq!(
                        num.kernel,
                        expected(p, s, mg, d, NUMBER_FAST_FRAC),
                        "number {p},{s} mg={mg} d={d}"
                    );
                }
            }
        }
    }
}
