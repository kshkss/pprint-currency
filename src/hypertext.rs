//! hypertext の [`Renderable`] 対応（feature "hypertext"）
//!
//! 書式を [`NumberFormat::encode_html`] / [`CurrencyFormat::encode_html`] で HTML 用に変換しておき、
//! `with_i32` / `with_i64` で値と組にすると、テンプレートのバッファへ直接書き出せる。

use alloc::borrow::Cow;
use core::marker::PhantomData;

use hypertext::{Buffer, Renderable, context::Node};

use crate::{CurrencyFormat, Encoding, NumberFormat, affix_len, max_len, sealed};

/// The encoding whose parts are escaped for HTML element content.
///
/// Formats with this encoding are made by [`NumberFormat::encode_html`] /
/// [`CurrencyFormat::encode_html`]. What they write is meant for element content and cannot be used
/// in attribute values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Html;
impl sealed::Sealed for Html {}
impl Encoding for Html {}

/// An HTML format paired with a value, a [`Renderable`] that can be embedded in hypertext templates.
///
/// This `struct` is created by the `with_i32` / `with_i64` methods of a format with the [`Html`]
/// encoding.
///
/// ```
/// use hypertext::prelude::*;
/// use pprint_currency::{CurrencyFormat, CurrencyParams};
///
/// let jpy = CurrencyFormat::new(CurrencyParams {
///     decimal: ".".into(),
///     group: ",".into(),
///     grouping: 3.into(),
///     min_grouping: 1,
///     min_int_digits: 1,
///     frac_digits: 0,
///     positive_prefix: "￥".into(),
///     positive_suffix: "".into(),
///     negative_prefix: "-￥".into(),
///     negative_suffix: "".into(),
/// })
/// .unwrap()
/// .encode_html();
/// let html = maud! { td { (jpy.with_i64(-1234567)) } }.render();
/// assert_eq!(html.as_inner(), "<td>-￥1,234,567</td>");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Formatted<'f, F, T> {
    format: &'f F,
    value: T,
}

/// 部品を hypertext と同じ規則（本文）でエスケープする。変わらなければそのまま返す
fn escape(s: Cow<'_, str>) -> Cow<'_, str> {
    let escaped = <str as Renderable<Node>>::render(&s).into_inner();
    // エスケープは文字を長くするだけなので、長さが同じなら何も変わっていない
    if escaped.len() == s.len() {
        s
    } else {
        Cow::Owned(escaped)
    }
}

impl<'a> NumberFormat<'a> {
    /// Converts the format into one whose parts (decimal separator, grouping separator, minus sign)
    /// are escaped for HTML element content.
    ///
    /// The escaping follows hypertext's rules for element content: `&`, `<` and `>` become character
    /// references. It is done only in this conversion, not when values are written.
    pub fn encode_html(self) -> NumberFormat<'a, Html> {
        let (decimal, group, minus_sign) = (
            escape(self.decimal),
            escape(self.group),
            escape(self.minus_sign),
        );
        NumberFormat {
            max_len: max_len(minus_sign.len(), &group, &decimal, self.min_int, self.frac),
            decimal,
            group,
            minus_sign,
            primary: self.primary,
            secondary: self.secondary,
            min_grouping: self.min_grouping,
            min_int: self.min_int,
            frac: self.frac,
            kernel: self.kernel,
            encoding: PhantomData,
        }
    }
}

impl<'a> CurrencyFormat<'a> {
    /// Converts the format into one whose parts (decimal separator, grouping separator, prefixes and
    /// suffixes) are escaped for HTML element content.
    ///
    /// The escaping follows hypertext's rules for element content: `&`, `<` and `>` become character
    /// references. It is done only in this conversion, not when values are written.
    ///
    /// ```
    /// use hypertext::prelude::*;
    /// use pprint_currency::{CurrencyFormat, CurrencyParams};
    ///
    /// let f = CurrencyFormat::new(CurrencyParams {
    ///     decimal: ".".into(),
    ///     group: ",".into(),
    ///     grouping: 3.into(),
    ///     min_grouping: 1,
    ///     min_int_digits: 1,
    ///     frac_digits: 0,
    ///     positive_prefix: "<".into(),
    ///     positive_suffix: ">".into(),
    ///     negative_prefix: "-<".into(),
    ///     negative_suffix: ">".into(),
    /// })?
    /// .encode_html();
    /// let html = maud! { span { (f.with_i64(1000)) } }.render();
    /// assert_eq!(html.as_inner(), "<span>&lt;1,000&gt;</span>");
    /// # Ok::<(), pprint_currency::FormatError>(())
    /// ```
    pub fn encode_html(self) -> CurrencyFormat<'a, Html> {
        let (decimal, group) = (escape(self.decimal), escape(self.group));
        let [np, ns] = self.nonneg_affix.map(escape);
        let [gp, gs] = self.neg_affix.map(escape);
        CurrencyFormat {
            max_len: max_len(
                affix_len([&np, &ns], [&gp, &gs]),
                &group,
                &decimal,
                self.min_int,
                self.frac,
            ),
            decimal,
            group,
            nonneg_affix: [np, ns],
            neg_affix: [gp, gs],
            primary: self.primary,
            secondary: self.secondary,
            min_grouping: self.min_grouping,
            min_int: self.min_int,
            frac: self.frac,
            kernel: self.kernel,
            encoding: PhantomData,
        }
    }
}

macro_rules! impl_renderable {
    ($($Format:ident)*) => {$(
        impl<'a> $Format<'a, Html> {
            /// Pairs the format with a value (an integer scaled by the number of fraction digits) so
            /// that it can be embedded in a template.
            pub fn with_i32(&self, value: i32) -> Formatted<'_, Self, i32> {
                Formatted { format: self, value }
            }

            /// Pairs the format with a value (an integer scaled by the number of fraction digits) so
            /// that it can be embedded in a template.
            pub fn with_i64(&self, value: i64) -> Formatted<'_, Self, i64> {
                Formatted { format: self, value }
            }
        }

        impl Renderable for Formatted<'_, $Format<'_, Html>, i32> {
            #[inline]
            fn render_to(&self, buffer: &mut Buffer) {
                // XSS SAFETY: 数字は ASCII（0-9）で、ほかの部品は encode_html でエスケープ済み。
                // Formatted は Html の書式からしか作れない
                self.format.write_i32(buffer.dangerously_get_string(), self.value);
            }
        }

        impl Renderable for Formatted<'_, $Format<'_, Html>, i64> {
            #[inline]
            fn render_to(&self, buffer: &mut Buffer) {
                // XSS SAFETY: i32 と同じ
                self.format.write_i64(buffer.dangerously_get_string(), self.value);
            }
        }
    )*};
}

impl_renderable!(NumberFormat CurrencyFormat);
