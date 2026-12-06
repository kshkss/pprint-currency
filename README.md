# pprint-currency
Pretty printer for currency and number on Rust

整数型（`i32` / `i64`）で表した固定小数点数を、ロケールの書式（桁区切り・小数点・通貨記号などの前後の文字列）で文字列にする。
書式の部品は直接指定するか、書式文字列（例: `"¤#,##0.00"`）と記号で指定する。`no_std`（`alloc` が必要）で使える。

```rust
use pprint_currency::{CurrencyFormat, CurrencyParams};

let jpy = CurrencyFormat::new(CurrencyParams {
    decimal: ".".into(),
    group: ",".into(),
    grouping: 3.into(),
    min_grouping: 1,
    frac_digits: 0,
    positive_prefix: "￥".into(),
    positive_suffix: "".into(),
    negative_prefix: "-￥".into(),
    negative_suffix: "".into(),
})?;
let mut s = String::new();
jpy.write_i64(&mut s, -1234567);
assert_eq!(s, "-￥1,234,567");
```

使い方と制限は [API ドキュメント](https://docs.rs/pprint-currency) にある。

## Features

feature `hypertext` を有効にすると、[hypertext](https://crates.io/crates/hypertext) のテンプレートに値を直接書き出せる。

```sh
cargo add pprint-currency --features hypertext
```

区切りの幅・`min_grouping`・小数桁数の組み合わせごとに、専用の処理を入れるかどうかを features で選べる。
どれを選んでも出力は同じで、専用の処理が無い組み合わせは汎用の処理で書き出す。feature の一覧は API ドキュメントにある。

```sh
# 例: 3 桁区切り・min_grouping 1・通貨の小数 0 桁と 2 桁だけに専用の処理を入れる
cargo add pprint-currency --no-default-features --features group-3,min-group-1,currency-frac-0,currency-frac-2
```

## テスト

```sh
python3 tools/gen.py <root> ja en en-IN de de-CH de-AT fr es sv he pt-PT > tests/cldr_params.json
node tools/golden.js <root> ja en en-IN de de-CH de-AT fr es sv he pt-PT > tests/golden.json
cargo test --release && cargo test
```

`tests/cldr_params.json` と `tests/golden.json`（Node の Intl.NumberFormat の出力、約 23MB）は生成物なのでリポジトリに含めていない。
無いときは Intl との照合テストは何もせずに終わる（参照実装との比較テストは常に動く）。
Node が持つ CLDR のバージョンと cldr-json のバージョンを揃えること
（Node 22.23.4 は CLDR 48.0 で、cldr-json 48.2.0 と一致した。48.0.0 とは RSD の小数桁数が違った）。

速度の目安: `cargo run --release --example bench`

## Acknowledgements

The integer-to-string conversion is based on the `branchlut` algorithm from
[miloyip/itoa-benchmark](https://github.com/miloyip/itoa-benchmark) by Milo Yip.
It uses comparison-based branching to determine the number of digits and a two-digit lookup table
to write digits from the most significant end. The slow path (`count_digits` and `Fwd` in `src/kernel.rs`)
is a port of its branching structure, and the fast path builds on the same idea, writing whole digit groups
(2 / 2+1 / 2+2 digits) so that no per-digit separator check is needed.

itoa-benchmark is distributed under the MIT License:

```
Copyright (C) 2014 Milo Yip

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.
```
