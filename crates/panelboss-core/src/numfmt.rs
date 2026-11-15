//! Number formatting that matches JavaScript, so exports are byte-identical
//! to those of the original web app (see `tests/golden.rs`).

/// Equivalent of JavaScript's `Number.prototype.toFixed(digits)`.
///
/// Differs from `format!("{:.N}")` in two ways: exact ties round away from
/// zero (Rust rounds them to even), and negative zero prints without a sign.
/// Valid for `digits <= 6` and `|x| < 1e21`.
pub fn to_fixed(x: f64, digits: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if x == 0.0 {
        return format!("{:.*}", digits, 0.0);
    }

    // Detect an exact tie: the digit after the cut is 5 and nothing follows.
    // 30 extra digits is far below the spacing of doubles in the range where
    // a tie can occur, so a "5000…" tail means the value is exactly a tie.
    const EXTRA: usize = 30;
    let mag = x.abs();
    let wide = format!("{:.*}", digits + EXTRA, mag);
    let tail = &wide[wide.len() - EXTRA..];
    let is_tie = tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0');

    let body = format!("{:.*}", digits, if is_tie { mag.next_up() } else { mag });
    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

/// Equivalent of JavaScript's `String(number)`: shortest round-trip digits,
/// no trailing `.0`, exponent notation below 1e-6 and from 1e21.
pub fn js_number(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }

    // `{:e}` yields the shortest round-trip mantissa, e.g. "1.35e2".
    let sci = format!("{:e}", x.abs());
    let (mantissa, exp) = sci.split_once('e').expect("LowerExp always contains 'e'");
    let exp: i32 = exp.parse().expect("LowerExp exponent is an integer");
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let k = digits.len() as i32;
    let n = exp + 1; // position of the decimal point relative to the digits

    let body = if k <= n && n <= 21 {
        format!("{digits}{}", "0".repeat((n - k) as usize))
    } else if 0 < n && n <= 21 {
        format!("{}.{}", &digits[..n as usize], &digits[n as usize..])
    } else if -6 < n && n <= 0 {
        format!("0.{}{digits}", "0".repeat((-n) as usize))
    } else {
        let e = n - 1;
        let sign = if e < 0 { '-' } else { '+' };
        if k == 1 {
            format!("{digits}e{sign}{}", e.abs())
        } else {
            format!("{}.{}e{sign}{}", &digits[..1], &digits[1..], e.abs())
        }
    };

    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_fixed_basic() {
        assert_eq!(to_fixed(40.64, 4), "40.6400");
        assert_eq!(to_fixed(3.0, 6), "3.000000");
        assert_eq!(to_fixed(-1.5, 4), "-1.5000");
        assert_eq!(to_fixed(1.005, 2), "1.00"); // 1.005 is just below the tie
    }

    #[test]
    fn to_fixed_ties_round_away_from_zero() {
        assert_eq!(to_fixed(0.03125, 4), "0.0313");
        assert_eq!(to_fixed(-0.03125, 4), "-0.0313");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(0.0078125, 6), "0.007813");
    }

    #[test]
    fn to_fixed_zero_and_tiny() {
        assert_eq!(to_fixed(-0.0, 4), "0.0000");
        assert_eq!(to_fixed(-0.00001, 4), "-0.0000");
        assert_eq!(to_fixed(f64::NAN, 4), "NaN");
    }

    #[test]
    fn js_number_matches_javascript() {
        assert_eq!(js_number(-135.0), "-135");
        assert_eq!(js_number(0.0), "0");
        assert_eq!(js_number(-0.0), "0");
        assert_eq!(js_number(13.5), "13.5");
        assert_eq!(js_number(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(js_number(0.000001), "0.000001");
        assert_eq!(js_number(1e-7), "1e-7");
        assert_eq!(js_number(1.4210854715202004e-14), "1.4210854715202004e-14");
        assert_eq!(js_number(1e21), "1e+21");
        assert_eq!(js_number(123456789012345680000.0), "123456789012345680000");
    }
}
