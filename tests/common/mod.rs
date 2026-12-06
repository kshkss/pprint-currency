//! テストで共有する参照実装と入力の値
#![allow(dead_code)]

use pprint_currency::CurrencyParams;

/// 参照実装: 10 進文字列を作り（整数部が最小桁数に足りなければ 0 で埋める）、右から 1 文字ずつ数えて区切りを入れる
pub fn reference(p: &CurrencyParams, v: i64) -> String {
    let d = p.frac_digits as usize;
    let digits = v.unsigned_abs().to_string();
    let width = d + p.min_int_digits as usize;
    let s = format!("{}{digits}", "0".repeat(width.saturating_sub(digits.len())));
    let (int, frac) = s.split_at(s.len() - d);
    let (pr, sc) = (
        p.grouping.primary() as usize,
        p.grouping.secondary() as usize,
    );
    let mut body = String::new();
    let grouping = int.len() >= pr + p.min_grouping as usize;
    let digits: Vec<char> = int.chars().collect();
    for (i, c) in digits.iter().enumerate() {
        let from_right = digits.len() - i; // この桁を含めて右に残る桁数
        if grouping && i > 0 && from_right >= pr && (from_right - pr).is_multiple_of(sc) {
            body.push_str(&p.group);
        }
        body.push(*c);
    }
    if d > 0 {
        body.push_str(&p.decimal);
        body.push_str(frac);
    }
    if v < 0 {
        format!("{}{}{}", p.negative_prefix, body, p.negative_suffix)
    } else {
        format!("{}{}{}", p.positive_prefix, body, p.positive_suffix)
    }
}

/// 共通の入力の値: 0、±1、±5、±10^k と ±(10^k ± 1)、i32 / i64 の MIN / MAX、固定の種から作った擬似乱数
pub fn values() -> Vec<i64> {
    let mut vals: Vec<i64> = vec![
        0,
        1,
        -1,
        5,
        -5,
        i64::MAX,
        i64::MIN,
        i32::MAX as i64,
        i32::MIN as i64,
    ];
    // miri は遅いので、桁数の境目を u32 と u64 の桁数に近いものだけにし、擬似乱数を使わない
    let ks: &[u32] = if cfg!(miri) {
        &[9, 18]
    } else {
        &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
        ]
    };
    for &k in ks {
        let p = 10i64.pow(k);
        vals.extend([p, p - 1, p + 1, -p, -(p - 1), -(p + 1)]);
    }
    let random = if cfg!(miri) { 0 } else { 300 };
    let mut x: u64 = 0x9E3779B97F4A7C15;
    for _ in 0..random {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        vals.push((x >> (x % 64)) as i64 * if x & 1 == 0 { 1 } else { -1 });
    }
    vals
}
