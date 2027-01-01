//! JavaScript `Math` semantics where they differ from Rust's `f64` methods, and
//! the handful of vector lengths the KKSS family computes.
//!
//! The kernels in this crate reproduce TypeScript twins bit for bit. Two lengths
//! that agree mathematically can differ in the last place, which is enough to
//! flip a tie, so every rounding in use has its own name here. Do not swap one
//! for another to tidy a caller.

/// `Math.round`: nearest integer, ties toward +infinity; keeps -0 for inputs
/// in [-0.5, -0]; NaN and infinities pass through. (Not `f64::round`, which
/// rounds ties away from zero.)
#[inline]
pub fn js_round(x: f64) -> f64 {
    let r = x.ceil();
    if r - 0.5 > x {
        r - 1.0
    } else {
        r
    }
}

/// V8's `Math.hypot` (`builtins/math.tq`) over `N` operands: any infinity wins,
/// then NaN, then a max-scaled Kahan-compensated sum of squares. `f64::hypot`
/// rounds differently in the last place.
#[inline]
fn hypot_n<const N: usize>(values: [f64; N]) -> f64 {
    let mut max = 0.0f64;
    let mut nan = false;
    for v in values {
        let v = v.abs();
        if v == f64::INFINITY {
            return f64::INFINITY;
        }
        nan |= v.is_nan();
        if v > max {
            max = v;
        }
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0f64;
    let mut compensation = 0.0f64;
    for v in values {
        let n = v.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

/// `Math.hypot(a, b)`.
#[inline]
pub fn hypot2(a: f64, b: f64) -> f64 {
    hypot_n([a, b])
}

/// `Math.hypot(a, b, c)`.
#[inline]
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    hypot_n([a, b, c])
}

/// `Math.max(a, b)` for operands the callers guarantee are not NaN.
#[inline]
pub fn max(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else {
        b
    }
}

/// `Math.min(a, b)` for operands the callers guarantee are not NaN.
#[inline]
pub fn min(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}

/// `Math.min(a, b)` with NaN and signed zeros handled as JavaScript does.
#[inline]
pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 && (a.is_sign_negative() || b.is_sign_negative()) {
        -0.0
    } else if b < a {
        b
    } else {
        a
    }
}

/// `Math.max(a, b)` with NaN and signed zeros handled as JavaScript does.
#[inline]
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a == 0.0 && b == 0.0 && (a.is_sign_positive() || b.is_sign_positive()) {
        0.0
    } else if b > a {
        b
    } else {
        a
    }
}

/// `js_min` except for a tie between zeros of different sign, where `b` wins.
#[inline]
pub fn min_or_last(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b {
        a
    } else {
        b
    }
}

/// `js_max` except for a tie between zeros of different sign, where `b` wins.
#[inline]
pub fn max_or_last(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        a
    } else {
        b
    }
}

/// The length as written in many formulas, with no scaling. It overflows early.
#[inline]
pub fn hypot3_plain(a: f64, b: f64, c: f64) -> f64 {
    (a * a + b * b + c * c).sqrt()
}

/// Max-scaled length without the compensated sum of [`hypot3`]. An infinity
/// wins over NaN.
#[inline]
pub fn hypot3_scaled(a: f64, b: f64, c: f64) -> f64 {
    if a.is_infinite() || b.is_infinite() || c.is_infinite() {
        return f64::INFINITY;
    }
    hypot3_scaled_nan(a, b, c)
}

/// [`hypot3_scaled`] where NaN wins over an infinity.
#[inline]
pub fn hypot3_scaled_nan(a: f64, b: f64, c: f64) -> f64 {
    if a.is_nan() || b.is_nan() || c.is_nan() {
        return f64::NAN;
    }
    let m = a.abs().max(b.abs()).max(c.abs());
    if m == f64::INFINITY || m == 0.0 {
        return m;
    }
    let (x, y, z) = (a / m, b / m, c / m);
    m * (x * x + y * y + z * z).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPECIAL: [f64; 15] = [
        0.0, -0.0, 0.5, -0.5, 0.499_999_999_999_999_94, -1.5, 2.5, 1.1e-8, 1e300, -1e300, 1e-300,
        4_503_599_627_370_497.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
    ];

    /// The special values, then random bit patterns and ordinary magnitudes.
    fn samples() -> Vec<f64> {
        let mut out = SPECIAL.to_vec();
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        for i in 0..90 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let bits = f64::from_bits(x);
            out.push(if i % 3 == 0 { bits } else { (x as i64 as f64) * 2f64.powi(-60) });
        }
        out
    }

    fn same(a: f64, b: f64) -> bool {
        a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
    }

    /// The copies these functions replaced, as they stood in the consumers.
    mod replaced {
        pub fn beam(a: f64, b: f64, c: f64) -> f64 {
            if a.is_infinite() || b.is_infinite() || c.is_infinite() {
                return f64::INFINITY;
            }
            if a.is_nan() || b.is_nan() || c.is_nan() {
                return f64::NAN;
            }
            let m = a.abs().max(b.abs()).max(c.abs());
            if m == 0.0 {
                return 0.0;
            }
            let x = a / m;
            let y = b / m;
            let z = c / m;
            m * (x * x + y * y + z * z).sqrt()
        }
        pub fn slivers(a: f64, b: f64, c: f64) -> f64 {
            let (x, y, z) = (a.abs(), b.abs(), c.abs());
            if x.is_nan() || y.is_nan() || z.is_nan() {
                return f64::NAN;
            }
            let max = x.max(y).max(z);
            if max == f64::INFINITY {
                return f64::INFINITY;
            }
            if max == 0.0 {
                return 0.0;
            }
            let (sx, sy, sz) = (x / max, y / max, z / max);
            max * (sx * sx + sy * sy + sz * sz).sqrt()
        }
        pub fn common_hypot(x: f64, y: f64, z: f64) -> f64 {
            let terms = [x.abs(), y.abs(), z.abs()];
            if terms.contains(&f64::INFINITY) {
                return f64::INFINITY;
            }
            let scale = terms.into_iter().fold(0.0, super::js_max);
            if scale == 0.0 {
                return 0.0;
            }
            let (mut sum, mut correction) = (0.0, 0.0);
            for term in terms {
                let ratio = term / scale;
                let increment = ratio * ratio - correction;
                let next = sum + increment;
                correction = (next - sum) - increment;
                sum = next;
            }
            sum.sqrt() * scale
        }
        pub fn common_round(x: f64) -> f64 {
            let lower = x.floor();
            let result = if x - lower >= 0.5 { lower + 1.0 } else { lower };
            result.copysign(x)
        }
        pub fn field_round(x: f64) -> f64 {
            if x.is_nan() || x.is_infinite() || x == 0.0 {
                return x;
            }
            let f = x.floor();
            let r = if x - f >= 0.5 { f + 1.0 } else { f };
            if r == 0.0 && x.is_sign_negative() {
                -0.0
            } else {
                r
            }
        }
        pub fn condition_max(a: f64, b: f64) -> f64 {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else if a == 0.0 && b == 0.0 {
                if a.is_sign_positive() || b.is_sign_positive() {
                    0.0
                } else {
                    -0.0
                }
            } else if a > b {
                a
            } else {
                b
            }
        }
        pub fn common_min(a: f64, b: f64) -> f64 {
            if a.is_nan() || b.is_nan() {
                f64::NAN
            } else if a.total_cmp(&b).is_lt() {
                a
            } else {
                b
            }
        }
    }

    #[test]
    fn replaced_copies_agree_bit_for_bit() {
        let v = samples();
        for &a in &v {
            assert!(same(js_round(a), replaced::common_round(a)), "round {a:e}");
            assert!(same(js_round(a), replaced::field_round(a)), "round {a:e}");
            for &b in &v {
                assert!(same(js_min(a, b), replaced::common_min(a, b)), "min {a:e} {b:e}");
                assert!(same(js_max(a, b), -replaced::common_min(-a, -b)), "max {a:e} {b:e}");
                assert!(same(js_max(a, b), replaced::condition_max(a, b)), "max {a:e} {b:e}");
                for &c in &v {
                    assert!(same(hypot3(a, b, c), replaced::common_hypot(a, b, c)), "{a:e} {b:e} {c:e}");
                    assert!(same(hypot3_scaled(a, b, c), replaced::beam(a, b, c)), "{a:e} {b:e} {c:e}");
                    assert!(same(hypot3_scaled_nan(a, b, c), replaced::slivers(a, b, c)), "{a:e} {b:e} {c:e}");
                }
            }
        }
    }

    #[test]
    fn exceptional_numbers() {
        assert_eq!(js_round(0.499_999_999_999_999_94), 0.0);
        assert!(js_round(-0.5).is_sign_negative());
        assert_eq!(js_round(-1.5), -1.0);
        assert!(js_min(0.0, -0.0).is_sign_negative());
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_max(f64::NAN, 1.0).is_nan());
        assert!(min_or_last(-0.0, 0.0).is_sign_positive());
        assert_eq!(hypot3(f64::NAN, f64::INFINITY, 0.0), f64::INFINITY);
        assert!(hypot3_scaled_nan(f64::NAN, f64::INFINITY, 0.0).is_nan());
        assert_eq!(hypot3(3.0, 4.0, 12.0), 13.0);
        assert!(hypot3(1e300, 1e300, 0.0).is_finite());
    }
}
