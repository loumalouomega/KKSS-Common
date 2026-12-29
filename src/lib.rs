//! Shared, dependency-free numeric kernels. All lengths are in caller units.
#[cfg(all(target_arch = "wasm32", feature = "wasm-api"))]
mod wasm;

/// Nearest integer with ties toward positive infinity, preserving negative zero.
pub fn js_round(x: f64) -> f64 {
    let lower = x.floor();
    let result = if x - lower >= 0.5 { lower + 1.0 } else { lower };
    result.copysign(x)
}

pub fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a.total_cmp(&b).is_lt() {
        a
    } else {
        b
    }
}

pub fn js_max(a: f64, b: f64) -> f64 {
    -js_min(-a, -b)
}

/// Scaled Euclidean norm with compensated summation and infinity before NaN.
pub fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    let terms = [x.abs(), y.abs(), z.abs()];
    if terms.contains(&f64::INFINITY) {
        return f64::INFINITY;
    }
    let scale = terms.into_iter().fold(0.0, js_max);
    if scale == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0;
    let mut correction = 0.0;
    for term in terms {
        let ratio = term / scale;
        let increment = ratio * ratio - correction;
        let next = sum + increment;
        correction = (next - sum) - increment;
        sum = next;
    }
    sum.sqrt() * scale
}

#[derive(Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AreaError {
    Coordinates = 1,
    Offsets = 2,
    ShortRing = 3,
    Overflow = 4,
    Capacity = 5,
}

/// Twice the algebraic area of each implicitly closed ring. Offsets count
/// vertices, starting at zero and ending one past the last vertex.
pub fn signed_double_areas(xy: &[f64], offsets: &[u32]) -> Result<Vec<f64>, AreaError> {
    if !xy.len().is_multiple_of(2) || !xy.iter().all(|v| v.is_finite()) {
        return Err(AreaError::Coordinates);
    }
    if offsets.first() != Some(&0)
        || offsets.last().copied().map(|n| n as usize) != Some(xy.len() / 2)
        || offsets.windows(2).any(|w| w[0] > w[1])
    {
        return Err(AreaError::Offsets);
    }
    let mut areas = Vec::new();
    areas
        .try_reserve_exact(offsets.len() - 1)
        .map_err(|_| AreaError::Capacity)?;
    for pair in offsets.windows(2) {
        let ring = &xy[2 * pair[0] as usize..2 * pair[1] as usize];
        if ring.len() < 6 {
            return Err(AreaError::ShortRing);
        }
        let mut area = 0.0;
        for i in (0..ring.len()).step_by(2) {
            let j = (i + 2) % ring.len();
            area += ring[i] * ring[j + 1] - ring[j] * ring[i + 1];
        }
        if !area.is_finite() {
            return Err(AreaError::Overflow);
        }
        areas.push(area);
    }
    Ok(areas)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exceptional_numbers() {
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert!(js_round(-0.5).is_sign_negative());
        assert_eq!(js_round(-1.5), -1.0);
        assert!(js_min(0.0, -0.0).is_sign_negative());
        assert!(js_max(-0.0, 0.0).is_sign_positive());
        assert!(js_max(f64::NAN, 1.0).is_nan());
        assert_eq!(hypot3(f64::NAN, f64::INFINITY, 0.0), f64::INFINITY);
        assert_eq!(hypot3(3.0, 4.0, 12.0), 13.0);
        assert!(hypot3(1e300, 1e300, 0.0).is_finite());
    }

    #[test]
    fn winding_and_invalid_ranges() {
        let xy = [0., 0., 4., 0., 0., 2., 0., 2., 4., 0., 0., 0.];
        assert_eq!(signed_double_areas(&xy, &[0, 3, 6]).unwrap(), [8., -8.]);
        assert_eq!(
            signed_double_areas(&xy, &[0, u32::MAX, 6]),
            Err(AreaError::Offsets)
        );
        assert_eq!(
            signed_double_areas(&xy, &[0, 4, 6]),
            Err(AreaError::ShortRing)
        );
        assert_eq!(signed_double_areas(&[], &[]), Err(AreaError::Offsets));
        assert!(signed_double_areas(&[], &[0]).unwrap().is_empty());
    }
}
