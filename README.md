# pprint-currency
Pretty printer for currency and number on Rust

Formats fixed-point numbers represented as integers (`i32` / `i64`) with locale-specific grouping
separators, decimal separators and prefixes and suffixes such as currency symbols. The parts of a
format are given either directly or as a pattern (such as `"¤#,##0.00"`) and the symbols to put in it.
The crate is `no_std` (it requires `alloc`).

```rust
use pprint_currency::{CurrencyFormat, CurrencyParams};

let jpy = CurrencyFormat::new(CurrencyParams {
    decimal: ".".into(),
    group: ",".into(),
    grouping: 3.into(),
    min_grouping: 1,
    min_int_digits: 1,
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

Usage and limitations are described in the [API documentation](https://docs.rs/pprint-currency).

## Features

With the `hypertext` feature, values can be written directly into
[hypertext](https://crates.io/crates/hypertext) templates.

```sh
cargo add pprint-currency --features hypertext
```

Cargo features select which combinations of grouping size, `min_grouping` and number of fraction
digits get a specialized code path. The output is the same whichever features are enabled;
combinations without a specialized code path are written by the generic code path. The list of
features is in the API documentation.

```sh
# Example: specialized code paths only for grouping by 3, min_grouping 1,
# and currencies with 0 or 2 fraction digits
cargo add pprint-currency --no-default-features --features group-3,min-group-1,currency-frac-0,currency-frac-2
```

## Testing

```sh
python3 tools/gen.py <root> ja en en-IN de de-CH de-AT fr es sv he pt-PT > tests/cldr_params.json
node tools/golden.js <root> ja en en-IN de de-CH de-AT fr es sv he pt-PT > tests/golden.json
cargo test --release && cargo test
```

`tests/cldr_params.json` and `tests/golden.json` (the output of Node's `Intl.NumberFormat`, about
23 MB) are generated files and are not in the repository. Without them, the tests that compare
against `Intl` do nothing (the tests that compare against the reference implementation always run).
The CLDR version in Node must match the version of cldr-json
(Node 22.23.4 has CLDR 48.0, which matched cldr-json 48.2.0; cldr-json 48.0.0 differed in the number
of fraction digits of RSD).

To get a rough idea of the speed: `cargo run --release --example bench`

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
